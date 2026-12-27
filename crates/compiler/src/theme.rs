//! Файлы темы целиком: все панели, макеты и масштабы.

use catalog::{Kind, Panel};
use project::{Design, Project, Scale, Source, color_keys};
use theme_io::{ColorFile, Font, FontSlot};

use crate::extra;
use crate::panel;
use crate::text::quoted;

/// Фон основного окна. Без отметки [`OWN_COLOR`] REAPER берёт вместо него — и
/// вместо цвета микшера — цвет окон Windows.
const WINDOW_BACKGROUND: &str = "col_main_bg";
const OWN_COLOR: i32 = i32::MIN;

/// Готовые тексты темы. Картинки добавляются к ним отдельно.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    /// `rtconfig.txt`.
    pub layout: String,
    /// `.ReaperTheme`.
    pub colors: String,
}

pub(crate) fn build(project: &Project) -> Theme {
    Theme {
        layout: layout(project),
        colors: colors(project),
    }
}

fn layout(project: &Project) -> String {
    let mut text = header(project);
    for (panel, design) in &project.panels {
        // Свои элементы и слои считаются вместе с тем, что тема добавляет сама.
        let extended = extra::extended(project, *panel, design).design;
        text.push_str(&format!("\n; {}\n", panel.prefix()));
        text.push_str(&customs(*panel, &extended));
        text.push_str(&panel::source(project, design, *panel, None, Scale::Normal));
        text.push_str(&layers(*panel, &extended));
    }
    for (panel, design) in &project.panels {
        text.push_str(&layouts(project, *panel, design));
    }
    text
}

/// Что REAPER красит в цвет трека, клипа и дубля: только сами клипы. Панель и
/// название тема красит правилами, поэтому их битов здесь нет.
const CLIP_TINT: u32 = 8 + 32 + 256;

/// Общие настройки темы.
fn header(project: &Project) -> String {
    let settings = &project.settings;
    let [strip, small, medium, full] = settings.track_heights;
    let mut lines = vec![
        "; Создано в ReaForge. Правки здесь пропадут при следующей сборке.".to_owned(),
        "version 7.0".to_owned(),
        "use_pngs 1".to_owned(),
        "use_overlays 1".to_owned(),
        "warnings all".to_owned(),
        format!("tinttcp {CLIP_TINT}"),
        "tcp_showborders 0".to_owned(),
        "mcp_showborders 0".to_owned(),
        "trans_showborders 0".to_owned(),
        format!("tcp_heights {strip} {small} {medium} {full}"),
        format!("tcp_folderindent {}", settings.folder_indent),
        format!("tcp_master_minheight {}", settings.min_master_height),
        format!("mcp_min_height {}", settings.min_mixer_height),
        format!("envcp_min_height {}", settings.min_envelope_height),
    ];
    for scale in Scale::ALL {
        let (above, percent) = (scale.starts_above(), scale.percent());
        lines.push(format!("misc_dpi_translate {above} {percent}"));
    }
    for parameter in &project.parameters {
        let title = quoted(&parameter.title);
        let (default, min, max) = (parameter.default, parameter.min, parameter.max);
        lines.push(format!(
            "define_parameter {} {title} {default} {min} {max}",
            parameter.id
        ));
    }
    lines.push(String::new());
    lines.join("\n")
}

/// Элемент с таким действием REAPER рисует, но нажатий он не получает: мышь
/// достаётся тому, что под ним.
const NO_ACTION: &str = "0";

/// Свои элементы надо объявить до того, как им задают свойства.
fn customs(panel: Panel, design: &Design) -> String {
    let mut text = String::new();
    for element in &design.elements {
        let Some(custom) = &element.custom else {
            continue;
        };
        let name = catalog::name(panel, &element.id, "");
        text.push_str(&format!("custom {name} {}", quoted(&custom.text)));
        if element.image_format().is_some() {
            let image = catalog::custom_image(panel, &element.id);
            let action = match element.is_button() {
                true => quoted(&custom.action),
                false => NO_ACTION.to_owned(),
            };
            text.push_str(&format!(" {action} {} {image}", quoted(&custom.hint)));
        }
        text.push('\n');
    }
    text
}

/// Порядок слоёв. REAPER поднимает элементы по одному, поэтому верхний идёт
/// последним. Внутри макета `front` не действует: порядок у темы общий.
/// Дополнительные секции микшера — не слой: REAPER всегда рисует их сверху.
fn layers(panel: Panel, design: &Design) -> String {
    let placed = |id: &str| {
        id != panel::EXTENDED_MIXER && catalog::kind(panel, id).is_some_and(Kind::is_placed)
    };
    let elements = design.elements.iter().rev();
    elements
        .filter(|element| placed(&element.id))
        .map(|element| format!("front {}\n", catalog::name(panel, &element.id, "")))
        .collect()
}

/// Макеты панели для всех масштабов и правила их замены.
fn layouts(project: &Project, panel: Panel, design: &Design) -> String {
    let mut text = String::new();
    let named = design.layouts.iter().map(|name| Some(name.as_str()));
    for layout in std::iter::once(None).chain(named) {
        let base = layout.unwrap_or_default();
        for scale in Scale::ALL {
            let name = scale.layout_name(base);
            // Основной вид в обычном масштабе уже записан вне макетов.
            if name.is_empty() {
                continue;
            }
            let quoted_name = quoted(&name);
            text.push_str(&format!("\nLayout {quoted_name}"));
            if scale != Scale::Normal {
                text.push_str(&format!(" \"{}\"", scale.percent()));
            }
            text.push('\n');
            text.push_str(&panel::source(project, design, panel, layout, scale));
            text.push_str("EndLayout\n");
            if scale != Scale::Normal {
                let above = scale.starts_above() as f32 / 100.0;
                let requested = quoted(base);
                text.push_str(&format!(
                    "layout_dpi_translate {requested} {above} {quoted_name}\n"
                ));
            }
        }
    }
    text
}

fn colors(project: &Project) -> String {
    let mut file = ColorFile::new(&project.name);
    for known in color_keys() {
        let key = known.key.as_str();
        match (project.window_color(known), known.source) {
            (Some(color), _) if key == WINDOW_BACKGROUND => {
                file.set_number(key, color.to_colorref() | OWN_COLOR);
            }
            (Some(color), _) => file.set_color(key, color),
            (None, Source::Number(number)) => file.set_number(key, number),
            (None, _) => {}
        }
    }
    for scale in Scale::ALL {
        for (index, font) in project.fonts.iter().enumerate() {
            let slot = panel::first_font(scale) + index + 1;
            let size = (f32::from(font.size) * scale.factor()).round() as u16;
            let font = Font {
                size,
                ..font.clone()
            };
            file.set_font(FontSlot::User(slot as u8), font);
        }
    }
    for (slot, font) in window_fonts(project) {
        file.set_font(slot, font);
    }
    file.to_text()
}

/// На сколько шрифт окна крупнее основного — как в стандартной теме REAPER.
const WINDOW_FONTS: [(FontSlot, u16); 5] = [
    (FontSlot::Label, 0),
    (FontSlot::LabelSmall, 2),
    (FontSlot::Timeline, 1),
    (FontSlot::MediaItem, 0),
    // У времени REAPER берёт только название шрифта: размер он подбирает сам,
    // чтобы надпись вошла в своё поле.
    (FontSlot::Transport, 0),
];

/// Шрифты того, что REAPER рисует вне раскладки: линейка, названия клипов,
/// подписи и время. Все они — шрифтом темы, иначе окно было бы набрано двумя.
fn window_fonts(project: &Project) -> Vec<(FontSlot, Font)> {
    let Some(main) = project.fonts.first() else {
        return Vec::new();
    };
    let sized = |extra: u16| Font {
        size: main.size + extra,
        ..main.clone()
    };
    let fonts = WINDOW_FONTS.into_iter();
    fonts.map(|(slot, extra)| (slot, sized(extra))).collect()
}
