//! Выбор шрифта: установленные на компьютере с поиском и шрифт из файла.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use project::{FontFile, Project};
use theme_io::Font;

use crate::editor::{Editor, Notice, editor};
use crate::fields::{CheckField, NumberField, Source};
use crate::files::{self, focus};
use crate::fonts::{css_name, is_bundled, same};
use crate::input::Input;
use crate::picker::reveal;
use crate::property;
use crate::text::t;

/// С этой толщины шрифт считается жирным.
const BOLD: u16 = 600;
const HEAVY: u16 = 700;
const REGULAR: u16 = 400;

/// Чей шрифт меняют.
#[derive(Clone, Debug, PartialEq)]
pub enum Subject {
    /// Все шрифты темы сразу.
    Theme,
    /// Шрифт темы с этим номером от нуля.
    Slot(usize),
    /// Надпись показанной панели.
    Text(String),
}

fn apply(editor: Editor, subject: &Subject, face: String, file: Option<FontFile>) {
    let keep = |project: &mut Project| {
        if let Some(file) = file {
            project.font_files.insert(face.clone(), file);
        }
    };
    match subject {
        Subject::Theme => editor.change(|project| {
            keep(project);
            editing::set_face(project, &face);
        }),
        Subject::Slot(index) => editor.change(|project| {
            keep(project);
            if let Some(font) = project.fonts.get_mut(*index) {
                font.face.clone_from(&face);
            }
            editing::tidy_fonts(project);
        }),
        Subject::Text(id) => {
            restyle(editor, id, |project, font| {
                keep(project);
                font.face.clone_from(&face);
            });
            editor.finish();
        }
    }
}

/// Меняет шрифт одной надписи. Правка продолжается, пока не вызван
/// [`Editor::finish`]: размер набирают по цифре.
fn restyle(mut editor: Editor, id: &str, change: impl FnOnce(&mut Project, &mut Font)) {
    let panel = editor.stage.peek().panel;
    let view = editor.view.peek().clone();
    let target = property::target();
    let mut has_room = true;
    editor.continue_theme(&format!("font {id}"), |project| {
        let current = project.panels.get(&panel).and_then(|design| {
            let own = editing::font(project, design, id, &view);
            own.or(project.fonts.first()).cloned()
        });
        if let Some(mut font) = current {
            change(project, &mut font);
            has_room = editing::set_font(project, panel, id, &view, target, font);
        }
    });
    if !has_room {
        let message = format!(
            "{} {}. {}",
            t(
                "У темы может быть не больше разных шрифтов, чем",
                "A theme cannot have more different fonts than",
            ),
            project::MAX_FONTS,
            t(
                "Возьмите шрифт и размер, которые уже есть у другой надписи.",
                "Use a font and size that another text already has.",
            ),
        );
        editor.notice.set(Some(Notice::Failure(message)));
    }
}

/// Поле со шрифтом: щелчок открывает список.
#[component]
pub fn FontPicker(
    name: String,
    /// `None` — шрифты разные или его выбирает REAPER.
    value: Option<String>,
    #[props(default)] source: Source,
    subject: Subject,
) -> Element {
    let editor = editor();
    let mut open = use_signal(|| false);
    let shown = value
        .clone()
        .unwrap_or_else(|| t("Разные", "Mixed").to_owned());
    let face = value.as_deref().map(css_name).unwrap_or_default();
    rsx! {
        div { class: source.class(),
            span { "{name}" }
            button {
                class: "swatch",
                "aria-label": "{name}",
                "aria-expanded": "{open}",
                title: "{shown}",
                style: "font-family:'{face}'",
                onclick: move |_| open.toggle(),
                span { "{shown}" }
            }
        }
        if open() {
            Faces {
                value,
                onchoose: move |(face, file)| {
                    open.set(false);
                    apply(editor, &subject, face, file);
                },
                onclose: move |()| open.set(false),
            }
        }
    }
}

/// Сначала шрифты, название которых начинается с набранного.
fn found(faces: &[String], typed: &str) -> Vec<String> {
    let typed = typed.trim().to_lowercase();
    let fits = |face: &&String| face.to_lowercase().contains(&typed);
    let mut found: Vec<String> = faces.iter().filter(fits).cloned().collect();
    found.sort_by_key(|face| !face.to_lowercase().starts_with(&typed));
    found
}

type Choice = (String, Option<FontFile>);

/// Список шрифтов с поиском. Каждый показан самим собой.
#[component]
fn Faces(
    value: Option<String>,
    onchoose: EventHandler<Choice>,
    onclose: EventHandler<()>,
) -> Element {
    let editor = editor();
    let mut typed = use_signal(String::new);
    let faces = use_memo(move || {
        let document = editor.document.read();
        // Шрифт из файла проекта годится и без установки: холст его покажет.
        let bundled = editor.bundled.read();
        let own = document.project().font_files.keys().chain(bundled.keys());
        let mut faces = editor.faces.read().clone();
        for face in own {
            if !faces.iter().any(|known| same(known, face)) {
                faces.push(face.clone());
            }
        }
        faces
    });
    let shown = found(&faces.read(), &typed.read());
    let from_file = move |_| {
        // Окно выбора файла переживает меню, в котором открыт список.
        spawn_forever(async move {
            if let Some(choice) = files::pick_font(editor).await {
                onchoose.call(choice);
            }
        });
    };
    rsx! {
        div { class: "faces", "data-unseen": "true", onmounted: reveal,
            Input {
                name: t("Найти шрифт", "Find a font"),
                placeholder: t("Найти шрифт", "Find a font"),
                value: typed(),
                oninput: move |text| typed.set(text),
                onkeydown: move |event: KeyboardEvent| match event.key() {
                    Key::Enter => {
                        // Список на экране мог отстать от набранного.
                        let found = found(&faces.peek(), &typed.peek());
                        if let Some(face) = found.into_iter().next() {
                            onchoose.call((face, None));
                        }
                    }
                    Key::Escape => {
                        event.stop_propagation();
                        onclose.call(());
                    }
                    _ => {}
                },
                onmounted: focus,
            }
            if shown.is_empty() {
                p { class: "hint",
                    {t(
                        "Такого шрифта на компьютере нет. Его можно взять из файла.",
                        "There is no such font on this computer. You can take it from a file.",
                    )}
                }
            }
            if !shown.is_empty() {
                div { class: "list", role: "listbox",
                    for face in shown {
                        button {
                            key: "{face}",
                            role: "option",
                            "aria-label": "{face}",
                            "aria-selected": "{value.as_ref() == Some(&face)}",
                            style: "font-family:'{css_name(&face)}'",
                            onclick: {
                                let face = face.clone();
                                move |_| onchoose.call((face.clone(), None))
                            },
                            "{face}"
                            if editor.bundled.read().contains_key(&face) {
                                i { {t("входит в REAPER", "comes with REAPER")} }
                            }
                        }
                    }
                }
            }
            button { onclick: from_file, {t("Из файла…", "From a file…")} }
        }
    }
}

/// Предупреждение о шрифте, которого нет на компьютере.
#[component]
pub fn Missing(face: String) -> Element {
    let mut editor = editor();
    let is_known = {
        let (faces, bundled) = (editor.faces.read(), editor.bundled.read());
        let mut known = faces.iter().chain(bundled.keys());
        faces.is_empty() || known.any(|known| same(known, &face))
    };
    if is_known {
        return rsx! {};
    }
    let file = editor
        .document
        .read()
        .project()
        .font_files
        .get(&face)
        .cloned();
    let is_bundled = is_bundled(&face);
    let title = t("Шрифт", "The font");
    let text = match (&file, is_bundled) {
        (Some(_), _) => t(
            "не установлен. REAPER берёт шрифты только из системы и покажет вместо него другой.",
            "is not installed. REAPER takes fonts only from the system and will show another one.",
        ),
        (None, true) => t(
            "входит в REAPER, но сам REAPER на этом компьютере не найден: на холсте вместо него другой.",
            "comes with REAPER, but REAPER was not found on this computer: the canvas shows another one.",
        ),
        (None, false) => t(
            "не установлен: REAPER покажет вместо него другой. Установите его или выберите другой.",
            "is not installed: REAPER will show another one. Install it or choose another.",
        ),
    };
    let name = face.clone();
    rsx! {
        p { class: "hint warning", role: "status", "{title} «{face}» {text}" }
        if let Some(file) = file {
            button {
                class: "add",
                onclick: move |_| {
                    let notice = match files::install_font(&name, &file) {
                        Ok(()) => Notice::Info(
                            t(
                                "Открылось окно шрифта: нажмите в нём «Установить».",
                                "The font window is open: press Install in it.",
                            )
                            .into(),
                        ),
                        Err(error) => Notice::Failure(error.to_string()),
                    };
                    editor.notice.set(Some(notice));
                },
                {t("Установить…", "Install…")}
            }
        }
    }
}

/// Шрифт всей темы — на вкладке «Тема».
#[component]
pub fn ThemeFont() -> Element {
    let editor = editor();
    let fonts = editor.fonts.read();
    let first = fonts.first().map(|font| font.face.clone());
    let is_same = fonts.iter().all(|font| Some(&font.face) == first.as_ref());
    let mut faces: Vec<String> = Vec::new();
    for font in fonts.iter() {
        if !faces.contains(&font.face) {
            faces.push(font.face.clone());
        }
    }
    rsx! {
        section {
            h2 { {t("Шрифт", "Font")} }
            FontPicker {
                name: t("Шрифт темы", "Theme font"),
                value: first.filter(|_| is_same),
                subject: Subject::Theme,
            }
            for face in faces {
                Missing { key: "{face}", face }
            }
            p { class: "hint",
                {t(
                    "Им набраны все надписи темы, линейка и названия клипов. Размер и свой шрифт одной надписи — по правой кнопке на ней.",
                    "All texts of the theme, the ruler and clip names use it. Size and an own font of one text are under the right button on it.",
                )}
            }
        }
    }
}

/// Шрифт надписи: какой, какого размера, жирный ли.
#[component]
pub fn FontRows(id: String, source: Source, children: Element) -> Element {
    let editor = editor();
    let (panel, view) = (editor.panel(), editor.view.read().clone());
    let document = editor.document.read();
    let project = document.project();
    let design = project.panels.get(&panel);
    let own = design.and_then(|design| editing::font(project, design, &id, &view));
    // Время без своего шрифта набрано основным.
    let font = own.or(project.fonts.first()).cloned();
    let Some(font) = font else {
        return rsx! {};
    };
    let main = project.fonts.first().map(|font| font.face.clone());
    let is_common = project.fonts.iter().all(|known| known.face == font.face);
    let face = font.face.clone();
    let resize = {
        let id = id.clone();
        move |size: f32| {
            // Нулевого размера у шрифта не бывает.
            let size = size.round().clamp(1.0, f32::from(u16::MAX)) as u16;
            restyle(editor, &id, |_, font| font.size = size);
        }
    };
    let embolden = {
        let id = id.clone();
        move |bold: bool| {
            let weight = if bold { HEAVY } else { REGULAR };
            restyle(editor, &id, |_, font| font.weight = weight);
            editor.finish();
        }
    };
    rsx! {
        div { class: "property", "data-property": "Font",
            FontPicker {
                name: t("Шрифт", "Font"),
                value: own.map(|font| font.face.clone()).or(main),
                source,
                subject: Subject::Text(id.clone()),
            }
            {children}
        }
        Missing { face: face.clone() }
        NumberField {
            name: t("Размер букв", "Text size"),
            value: Some(f32::from(font.size)),
            source,
            onchange: resize,
        }
        CheckField {
            name: t("Жирный", "Bold"),
            value: font.weight >= BOLD,
            source,
            onchange: embolden,
        }
        if !is_common {
            button {
                class: "add",
                onclick: move |_| editor.change(|project| editing::set_face(project, &face)),
                {t("Этим шрифтом — вся тема", "Use this font for the whole theme")}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_that_start_with_the_typed_go_first() {
        let faces = ["Arial", "Arial Black", "Segoe UI", "Yu Gothic UI"].map(str::to_owned);
        assert_eq!(found(&faces, " ui "), ["Segoe UI", "Yu Gothic UI"]);
        assert_eq!(found(&faces, "ARIAL B"), ["Arial Black"]);
        assert_eq!(found(&faces, "yu")[0], "Yu Gothic UI");
        assert_eq!(found(&faces, "").len(), 4);
    }
}
