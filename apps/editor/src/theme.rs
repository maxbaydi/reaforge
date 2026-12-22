//! Вкладка «Тема»: палитра, набор иконок и общие настройки.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use library::{IconError, Iconify, Item, OWN, Part, SIGN_SETS, SignSet, Signs};
use project::{Palette, Role};

use crate::editor::{Editor, Notice, editor};
use crate::fields::{Choice, TextField};
use crate::files;
use crate::font::ThemeFont;
use crate::icon::{Icon, PIPETTE};
use crate::messages;
use crate::more::More;
use crate::paint::role;
use crate::picker::ColorField;
use crate::settings;
use crate::setup::{Fonts, Parameters, Sizes};
use crate::skins::{RemoveItem, keep};
use crate::text::t;

#[component]
pub fn Theme() -> Element {
    rsx! {
        Palettes {}
        SignSets {}
        ThemeFont {}
        More {
            OwnPalette {}
            Colors {}
            Fonts {}
            Sizes {}
            Parameters {}
        }
    }
}

/// Цвета, по которым палитру узнают с первого взгляда.
const STRIP: [Role; 6] = [
    Role::Ground,
    Role::Panel,
    Role::Control,
    Role::Text,
    Role::Accent,
    Role::Solo,
];

/// Готовые и свои палитры: щелчок перекрашивает всю тему.
#[component]
fn Palettes() -> Element {
    let editor = editor();
    let library = editor.library.read();
    let current = editor.palette.read();
    let palettes = library.iter().filter_map(|item| match &item.part {
        Part::Palette(palette) => Some((item.clone(), palette.clone())),
        _ => None,
    });
    rsx! {
        section {
            h2 { {t("Палитра", "Palette")} }
            div { class: "palettes",
                for (item , palette) in palettes {
                    PaletteButton {
                        key: "{item.names.0}{item.is_own()}",
                        chosen: is_same(&palette, &current),
                        item,
                        palette,
                    }
                }
            }
            button { class: "add", onclick: move |_| editor.show_snapshot(),
                Icon { drawing: PIPETTE }
                {t("Цвета со снимка…", "Colors from a screenshot…")}
            }
        }
    }
}

/// Полоска цветов палитры.
#[component]
pub fn Strip(palette: Palette) -> Element {
    rsx! {
        span { class: "strip",
            for role in STRIP {
                i { key: "{role:?}", style: "background:{palette.color(role)}" }
            }
        }
    }
}

/// Сохраняет палитру темы к остальным заготовкам.
#[component]
fn OwnPalette() -> Element {
    let editor = editor();
    let mut name = use_signal(String::new);
    let save = move |_| {
        let palette = editor.palette.peek().clone();
        keep(name.peek().trim(), Part::Palette(palette));
        name.set(String::new());
    };
    rsx! {
        section {
            TextField {
                name: t("Имя палитры", "Palette name"),
                value: name(),
                onchange: move |text| name.set(text),
            }
            button { disabled: name.read().trim().is_empty(), onclick: save,
                {t("Сохранить палитру", "Save the palette")}
            }
        }
    }
}

/// Незаданный цвет палитры равен цвету по умолчанию, поэтому сравнивается то,
/// что видно.
fn is_same(a: &Palette, b: &Palette) -> bool {
    Role::ALL
        .into_iter()
        .all(|role| a.color(role) == b.color(role))
}

#[component]
fn PaletteButton(item: Item, palette: Palette, chosen: bool) -> Element {
    let editor = editor();
    let name = t(item.names.0.clone(), item.names.1.clone());
    let is_own = item.is_own();
    let shown = palette.clone();
    rsx! {
        div { class: "preset",
            button {
                class: "palette",
                "aria-label": "{name}",
                "aria-pressed": "{chosen}",
                onclick: move |_| {
                    let palette = palette.clone();
                    editor.change(|project| project.palette = palette);
                },
                Strip { palette: shown }
                "{name}"
            }
            if is_own {
                RemoveItem { name: name.clone(), item }
            }
        }
    }
}

/// Назначения цветов: заголовок и то, что под ним.
pub fn role_groups() -> [(&'static str, &'static [Role]); 5] {
    [
        (
            t("Фоны", "Backgrounds"),
            &[
                Role::Ground,
                Role::Panel,
                Role::PanelRaised,
                Role::PanelSunken,
                Role::Selected,
                Role::Line,
            ],
        ),
        (
            t("Управление", "Controls"),
            &[Role::Control, Role::Field, Role::Accent],
        ),
        (
            t("Текст", "Text"),
            &[Role::Text, Role::TextQuiet, Role::TextBright],
        ),
        (
            t("Состояния", "States"),
            &[
                Role::Mute,
                Role::Solo,
                Role::Record,
                Role::Monitor,
                Role::Effects,
                Role::Automation,
            ],
        ),
        (
            t("Индикатор", "Meter"),
            &[Role::MeterLow, Role::MeterMid, Role::MeterHigh],
        ),
    ]
}

/// Все цвета палитры по назначению.
#[component]
fn Colors() -> Element {
    let editor = editor();
    let palette = editor.palette.read();
    rsx! {
        section {
            for (title , roles) in role_groups() {
                div { key: "{title}", class: "group",
                    h3 { {title} }
                    for known in roles.iter().copied() {
                        ColorField {
                            key: "{known:?}",
                            name: role(known),
                            value: palette.color(known),
                            onchange: move |color| {
                                editor
                                    .continue_theme(
                                        &format!("palette {known:?}"),
                                        |project| project.palette.set(known, color),
                                    );
                            },
                        }
                    }
                }
            }
        }
    }
}

/// Скачивает набор вне потока окна.
async fn download(set: SignSet) -> Result<Signs, IconError> {
    let work = move || Iconify::new(&settings::icons()).signs(&set);
    let result = tokio::task::spawn_blocking(work).await;
    result.unwrap_or_else(|error| Err(IconError::BadAnswer(error.to_string())))
}

/// Набор из библиотеки, а если его там ещё нет — из каталога.
async fn signs(mut editor: Editor, set: SignSet) -> Result<Signs, IconError> {
    let kept = editor
        .library
        .peek()
        .iter()
        .find_map(|item| match &item.part {
            Part::Signs(signs) if signs.set == set.id => Some(signs.clone()),
            _ => None,
        });
    if let Some(kept) = kept {
        return Ok(kept);
    }
    let signs = download(set).await?;
    let library = settings::library();
    // Без копии набор работает так же, просто скачается ещё раз.
    if library.save(set.title, Part::Signs(signs.clone())).is_ok() {
        editor.library.set(library.items());
    }
    Ok(signs)
}

/// Набор иконок: одним щелчком меняет знаки всей темы.
#[component]
fn SignSets() -> Element {
    let mut editor = editor();
    let document = editor.document.read();
    let art = &document.project().art;
    let folders = art.signs.values().filter_map(|file| file.split_once('/'));
    let sets: BTreeSet<&str> = folders.map(|(set, _)| set).collect();
    let credits = sets.iter().filter_map(|set| art.credits.get(*set));
    let credits: Vec<String> = credits
        .map(|credit| format!("{}, {}", credit.author, credit.license))
        .collect();
    let has_own = sets.contains(OWN);
    let mut working = use_signal(|| false);
    let choose = move |set: SignSet| async move {
        working.set(true);
        match signs(editor, set).await {
            Ok(signs) => editor.change(|project| signs.put(&mut project.art)),
            Err(error) => {
                let notice = Notice::Failure(messages::icons(&error));
                editor.notice.set(Some(notice));
            }
        }
        working.set(false);
    };
    rsx! {
        section {
            h2 { {t("Иконки", "Icons")} }
            div { class: "choices",
                Choice {
                    name: t("Встроенные", "Built-in"),
                    chosen: sets.is_empty(),
                    disabled: working(),
                    onclick: move |_| editor.change(|project| project.art.clear_signs()),
                }
                for set in SIGN_SETS {
                    Choice {
                        key: "{set.id}",
                        name: set.title,
                        chosen: !has_own && sets.contains(set.id),
                        disabled: working(),
                        onclick: move |_| choose(set),
                    }
                }
                Choice {
                    name: t("Свои файлы…", "Own files…"),
                    chosen: has_own,
                    disabled: working(),
                    onclick: move |_| async move {
                        let files = files::pick_pictures().await;
                        if !files.is_empty() {
                            editor.accept(files, None);
                        }
                    },
                }
            }
            p { class: "hint",
                if credits.is_empty() {
                    {t(
                        "Набор меняет иконки на всех кнопках сразу. Свои файлы можно бросить прямо в окно: mute.svg, solo.svg, play.svg.",
                        "A set replaces the icons on all buttons. Drop your own files right into the window: mute.svg, solo.svg, play.svg.",
                    )}
                } else {
                    {credits.join("; ")}
                }
            }
        }
    }
}
