//! Выбор знака: встроенный, надпись, из каталога или из своего файла.

use base64::prelude::{BASE64_STANDARD, Engine};
use dioxus::prelude::*;
use library::{Found, IconError, Iconify};
use project::{Glyph, Icon};

use crate::editor::{Notice, editor};
use crate::fields::{Choice, TextField};
use crate::files;
use crate::look::change;
use crate::messages;
use crate::settings;
use crate::signs;
use crate::text::t;

/// Знак на картинках. Внешний `None` — у картинок он разный, внутренний — его
/// выбирает сама программа.
#[component]
pub fn GlyphField(images: Vec<String>, value: Option<Option<Glyph>>) -> Element {
    let mut open = use_signal(|| false);
    let name = t("Знак", "Sign");
    let shown = match &value {
        None => t("разные", "mixed").to_owned(),
        Some(None) => t("Общий", "Common").to_owned(),
        Some(Some(Glyph::None)) => t("Нет", "None").to_owned(),
        Some(Some(Glyph::Icon(icon))) => signs::icon(*icon).to_owned(),
        Some(Some(Glyph::Text(text))) => format!("«{text}»"),
        Some(Some(Glyph::File(file))) => file.clone(),
    };
    rsx! {
        div { class: "field",
            span { {name} }
            button {
                class: "swatch",
                "aria-label": name,
                "aria-expanded": "{open}",
                onclick: move |_| open.toggle(),
                "{shown}"
            }
        }
        if open() {
            Glyphs { images, value: value.flatten() }
        }
    }
}

fn set(images: &[String], glyph: &Option<Glyph>) {
    change(images, "glyph", |picture| picture.glyph.clone_from(glyph));
}

#[component]
fn Glyphs(images: Vec<String>, value: Option<Glyph>) -> Element {
    let editor = editor();
    let choose = {
        let images = images.clone();
        move |glyph: Option<Glyph>| {
            set(&images, &glyph);
            editor.finish();
        }
    };
    let (common, none, builtin) = (choose.clone(), choose.clone(), choose);
    let text = match &value {
        Some(Glyph::Text(text)) => text.clone(),
        _ => String::new(),
    };
    let write = {
        let images = images.clone();
        move |text: String| {
            let glyph = (!text.is_empty()).then_some(Glyph::Text(text));
            set(&images, &glyph);
        }
    };
    let own = {
        let images = images.clone();
        move |_| {
            let images = images.clone();
            async move {
                let Some((name, file)) = files::pick_picture(editor).await else {
                    return;
                };
                editor.change(|project| {
                    let glyph = Glyph::File(project.art.add_file(&name, file));
                    editing::change_pictures(project, &images, |picture| {
                        picture.glyph = Some(glyph.clone());
                    });
                });
            }
        }
    };
    rsx! {
        div { class: "glyphs",
            div { class: "choices",
                Choice {
                    name: t("Общий знак", "Common sign"),
                    chosen: value.is_none(),
                    onclick: move |_| common(None),
                }
                Choice {
                    name: t("Без знака", "No sign"),
                    chosen: value == Some(Glyph::None),
                    onclick: move |_| none(Some(Glyph::None)),
                }
                button { onclick: own, {t("Свой рисунок…", "Own picture…")} }
            }
            TextField { name: t("Надпись", "Text"), value: text, onchange: write }
            Search { images }
            div { class: "icons",
                for icon in Icon::ALL {
                    button {
                        key: "{icon:?}",
                        title: signs::icon(icon),
                        "aria-label": signs::icon(icon),
                        "aria-pressed": "{value == Some(Glyph::Icon(icon))}",
                        onclick: {
                            let choose = builtin.clone();
                            move |_| choose(Some(Glyph::Icon(icon)))
                        },
                        dangerous_inner_html: art::icon_svg(icon),
                    }
                }
            }
        }
    }
}

/// Ищет в каталоге вне потока окна.
async fn search(words: String) -> Result<Vec<Found>, IconError> {
    let work = move || Iconify::new(&settings::icons()).search(&words);
    let result = tokio::task::spawn_blocking(work).await;
    result.unwrap_or_else(|error| Err(IconError::BadAnswer(error.to_string())))
}

/// Поиск в каталоге. Запрос уходит только по нажатию.
#[component]
fn Search(images: Vec<String>) -> Element {
    let mut editor = editor();
    let mut words = use_signal(String::new);
    let mut found: Signal<Option<Vec<Found>>> = use_signal(|| None);
    let mut working = use_signal(|| false);
    let name = t("Найти в каталоге", "Search the catalogue");
    let start = move || async move {
        let sought = words.peek().trim().to_owned();
        if sought.is_empty() || *working.peek() {
            return;
        }
        working.set(true);
        match search(sought).await {
            Ok(icons) => found.set(Some(icons)),
            Err(error) => {
                let notice = Notice::Failure(messages::icons(&error));
                editor.notice.set(Some(notice));
            }
        }
        working.set(false);
    };
    rsx! {
        div { class: "find",
            input {
                r#type: "text",
                "aria-label": name,
                placeholder: name,
                value: "{words}",
                oninput: move |event| words.set(event.value()),
                onkeydown: move |event| async move {
                    if event.key() == Key::Enter {
                        start().await;
                    }
                },
            }
            button { disabled: working(), onclick: move |_| start(), {t("Найти", "Search")} }
        }
        match found.read().as_ref() {
            None => rsx! {
                p { class: "hint",
                    {t(
                        "Иконки Iconify со свободными лицензиями. Слова — английские: save, grid, piano.",
                        "Iconify icons with free licenses, for example: save, grid, piano.",
                    )}
                }
            },
            Some(icons) if icons.is_empty() => rsx! {
                p { class: "hint",
                    {t(
                        "Ничего не нашлось. Попробуйте другое английское слово.",
                        "Nothing found. Try another word.",
                    )}
                }
            },
            Some(icons) => rsx! {
                div { class: "icons",
                    for icon in icons.iter().cloned() {
                        FoundIcon { key: "{icon.id}", icon, images: images.clone() }
                    }
                }
            },
        }
    }
}

#[component]
fn FoundIcon(icon: Found, images: Vec<String>) -> Element {
    let editor = editor();
    // Чужая разметка показывается картинкой: сценарии в ней не выполняются.
    let data = BASE64_STANDARD.encode(icon.file.bytes());
    let title = format!("{} — {}", icon.id, icon.credit.license);
    rsx! {
        button {
            title: "{title}",
            "aria-label": "{icon.id}",
            onclick: move |_| {
                editor
                    .change(|project| {
                        let glyph = Glyph::File(icon.put(&mut project.art));
                        editing::change_pictures(
                            project,
                            &images,
                            |picture| {
                                picture.glyph = Some(glyph.clone());
                            },
                        );
                    });
            },
            i { style: "--drawing:url(data:image/svg+xml;base64,{data})" }
        }
    }
}
