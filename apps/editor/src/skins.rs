//! Виды: выбор заготовки и точная настройка.

use base64::prelude::{BASE64_STANDARD, Engine};
use catalog::Format;
use dioxus::prelude::*;
use library::{Item, Part};
use project::{ItemSkin, Project, ScrollSkin, Shape, Skin, suits};

use crate::editor::{Notice, editor};
use crate::fields::Choice;
use crate::icon::{self, Icon, IconButton};
use crate::input::Input;
use crate::looks::{ThemeLooks, has_choice};
use crate::settings;
use crate::shape::{QuickSettings, Settings, change};
use crate::text::t;

fn is_same_kind(a: &Shape, b: &Shape) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

/// Имя вида, который появляется вместе с первой правкой.
pub fn first_name(format: Format) -> &'static str {
    match format {
        Format::Scrollbar => t("Прокрутка", "Scrollbar"),
        _ => t("Фон", "Background"),
    }
}

/// Вид, которым нарисована картинка, и есть ли он в теме. Прокрутка без вида
/// нарисована видом по умолчанию: первая же правка добавит его в тему.
pub fn worn(project: &Project, image: &str, format: Format) -> Option<(Skin, bool)> {
    if let Some(skin) = editing::skin_for(project, image, format) {
        return Some((skin.clone(), true));
    }
    (format == Format::Scrollbar).then(|| {
        let id = first_name(format).to_owned();
        let shape = Shape::Scroll(ScrollSkin::default());
        (Skin { id, shape }, false)
    })
}

/// Главное в виде выбранного: заготовки, цвет, скругление и то, что изменится.
#[component]
pub fn SkinBasics(format: Format, images: Vec<String>) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let Some((skin, is_known)) = worn(document.project(), &images[0], format) else {
        return rsx! {
            button { class: "add", onclick: move |_| add_skin(&images, format),
                Icon { drawing: icon::ADD }
                {t("Добавить фон со скруглением", "Add a background with round corners")}
            }
        };
    };
    rsx! {
        Presets { skin: skin.clone() }
        Settings { skin: skin.clone(), is_main: true }
        if is_known {
            Scope { id: skin.id, format, images }
        }
    }
}

/// Остальные настройки вида, его имя и место в библиотеке.
#[component]
pub fn SkinDetails(format: Format, images: Vec<String>) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    let Some((skin, is_known)) = worn(project, &images[0], format) else {
        // Фон без вида можно нарисовать пластиной, которая в теме уже есть.
        let has_choice = has_choice(project, format);
        return rsx! {
            if has_choice {
                section {
                    h2 { {t("Вид", "Look")} }
                    ThemeLooks { format, images }
                }
            }
        };
    };
    rsx! {
        if is_known {
            section {
                Head { skin: skin.clone(),
                    ThemeLooks { format, images }
                }
            }
        }
        section {
            Settings { skin, is_main: false }
        }
    }
}

/// Кого коснётся правка: всех, кто нарисован этим видом, или только выбранного.
#[component]
pub fn Scope(
    id: String,
    format: Format,
    images: Vec<String>,
    /// Человек решил сам: `true` — менять всех, `false` — только это.
    #[props(default)]
    onchoose: EventHandler<bool>,
) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let is_shared = editing::is_shared(document.project(), &id, &images);
    // У фонов общего вида нет, и вернуться не к чему.
    if !is_shared && format == Format::Backdrop {
        return rsx! {};
    }
    let own = id.clone();
    rsx! {
        div { class: "field",
            span { {t("Менять", "Change")} }
            div { class: "choices",
                Choice {
                    name: t("У всех таких", "All of them"),
                    chosen: is_shared,
                    onclick: move |_| {
                        onchoose.call(true);
                        if !is_shared {
                            editor.change(|project| editing::remove_skin(project, &id));
                        }
                    },
                }
                Choice {
                    name: t("Только здесь", "Only here"),
                    chosen: !is_shared,
                    onclick: move |_| {
                        onchoose.call(false);
                        if is_shared {
                            editor
                                .change(|project| {
                                    editing::own_skin(project, &images, format);
                                });
                        }
                    },
                }
                if !is_shared {
                    button {
                        onclick: move |_| {
                            onchoose.call(true);
                            editor.change(|project| editing::spread_skin(project, &own));
                        },
                        {t("Сделать так у всех", "Apply to all of them")}
                    }
                }
            }
        }
    }
}

/// Вид клипа. Пока тема его не задала, клип — простой прямоугольник, а первая же
/// правка добавляет вид в тему.
fn item_skin() -> Skin {
    let document = editor().document;
    let document = document.read();
    let mut skins = document.project().art.skins.iter();
    let known = skins.find(|skin| suits(&skin.shape, Format::Item));
    known.cloned().unwrap_or_else(|| Skin {
        id: t("Клип", "Clip").to_owned(),
        shape: Shape::Item(ItemSkin::default()),
    })
}

/// Форма клипа в быстром меню.
#[component]
pub fn ItemQuick() -> Element {
    let skin = item_skin();
    rsx! {
        QuickSettings { skin: skin.clone() }
        GapHint { skin }
    }
}

/// Главное в форме клипа, а для `is_main: false` — остальное.
#[component]
pub fn ItemShape(is_main: bool) -> Element {
    let skin = item_skin();
    rsx! {
        Settings { skin: skin.clone(), is_main }
        if is_main {
            GapHint { skin }
        }
    }
}

/// Чего ждать от просвета: спрятать в нём волну тема не может.
#[component]
fn GapHint(skin: Skin) -> Element {
    let has_gap = matches!(&skin.shape, Shape::Item(item) if item.gap > 0.0);
    rsx! {
        if has_gap {
            p { class: "hint",
                {t(
                    "Волну REAPER рисует до самого края клипа, поэтому в просвете её видно.",
                    "REAPER draws the waveform up to the very edge of the clip, so it shows in the gap.",
                )}
            }
        }
    }
}

#[component]
pub fn ItemPresets() -> Element {
    rsx! {
        Presets { skin: item_skin() }
    }
}

/// Добавляет вид по умолчанию нужного рода.
fn add_skin(images: &[String], format: Format) {
    let editor = editor();
    let library = editor.library.peek();
    let shape = library.iter().find_map(|item| match &item.part {
        Part::Skin(shape) if suits(shape, format) => Some((item.names.clone(), shape.clone())),
        _ => None,
    });
    if let Some((names, shape)) = shape {
        editor.change(|project| {
            editing::add_skin(project, images, &t(names.0, names.1), shape);
        });
    }
}

/// Все виды темы, когда ничего не выбрано.
#[component]
pub fn SkinList(
    /// Вид, открытый для правки.
    mut open: Signal<Option<String>>,
) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let skins = &document.project().art.skins;
    let shown = skins
        .iter()
        .find(|skin| open.read().as_ref() == Some(&skin.id));
    rsx! {
        section {
            h2 { {t("Виды темы", "Looks of the theme")} }
            div { class: "samples",
                for skin in skins {
                    Sample {
                        key: "{skin.id}",
                        name: skin.id.clone(),
                        shape: skin.shape.clone(),
                        chosen: open.read().as_ref() == Some(&skin.id),
                        titled: true,
                        onclick: {
                            let id = skin.id.clone();
                            move |()| {
                                let is_open = open.peek().as_ref() == Some(&id);
                                open.set((!is_open).then(|| id.clone()));
                            }
                        },
                    }
                }
            }
            p { class: "hint",
                {t(
                    "Выберите элемент на панели, чтобы увидеть и поменять его вид.",
                    "Select an element on the panel to see and change its look.",
                )}
            }
        }
        if let Some(skin) = shown.cloned() {
            section { key: "{skin.id}",
                Head { skin: skin.clone() }
                Presets { skin: skin.clone() }
            }
            section {
                Settings { skin: skin.clone(), is_main: true }
                Settings { skin, is_main: false }
            }
        }
    }
}

/// Имя вида, его удаление и копия в библиотеку. Под заголовком — то, чем этот вид
/// можно сменить.
#[component]
fn Head(skin: Skin, children: Element) -> Element {
    let editor = editor();
    let id = skin.id.clone();
    let document = editor.document.read();
    let mut same_kind = document.project().art.skins.iter();
    let first = same_kind.find(|known| is_same_kind(&known.shape, &skin.shape));
    // Первый вид рода — общий: картинки без своего вида рисуются им. Пластины
    // общими не бывают.
    let is_plate = matches!(skin.shape, Shape::Plate(_));
    let is_common = !is_plate && first.is_some_and(|first| first.id == id);
    let remove = {
        let id = id.clone();
        move |()| editor.change(|project| editing::remove_skin(project, &id))
    };
    rsx! {
        div { class: "row title-row",
            h2 { {t("Вид", "Look")} " «{id}»" }
            if !is_common {
                IconButton {
                    name: t("Удалить вид", "Delete the look"),
                    drawing: icon::REMOVE,
                    onclick: remove,
                }
            }
        }
        {children}
        Rename { id: id.clone() }
        div { class: "choices",
            button { onclick: move |_| keep(&skin.id, Part::Skin(skin.shape.clone())),
                {t("Сохранить в библиотеку", "Save to the library")}
            }
        }
    }
}

/// Готовые виды того же рода.
#[component]
fn Presets(skin: Skin) -> Element {
    let editor = editor();
    let library = editor.library.read();
    let is_kin =
        |item: &&Item| matches!(&item.part, Part::Skin(shape) if is_same_kind(shape, &skin.shape));
    let presets: Vec<Item> = library.iter().filter(is_kin).cloned().collect();
    rsx! {
        div { class: "samples",
            for item in presets {
                Preset { key: "{item.names.0}{item.is_own()}", skin: skin.clone(), item }
            }
        }
    }
}

/// Имя вида. Занятое или пустое имя не применяется.
#[component]
fn Rename(id: String) -> Element {
    let editor = editor();
    let name = t("Имя вида", "Look name");
    let shown = id.clone();
    rsx! {
        label { class: "field",
            span { {name} }
            Input {
                name,
                value: shown,
                onchange: move |name: String| {
                    editor
                        .change(|project| {
                            editing::rename_skin(project, &id, &name);
                        });
                },
            }
        }
    }
}

/// Заготовка из библиотеки: щелчок заменяет настройки вида.
#[component]
fn Preset(skin: Skin, item: Item) -> Element {
    let Part::Skin(shape) = item.part.clone() else {
        return rsx! {};
    };
    let name = t(item.names.0.clone(), item.names.1.clone());
    let is_own = item.is_own();
    rsx! {
        div { class: "preset",
            Sample {
                name: name.clone(),
                shape: shape.clone(),
                chosen: shape == skin.shape,
                onclick: move |()| {
                    change(&skin, "preset", |known| *known = shape.clone());
                    editor().finish();
                },
            }
            if is_own {
                RemoveItem { name, item }
            }
        }
    }
}

/// Кнопка, на которой вид нарисован в цветах темы.
#[component]
pub fn Sample(
    name: String,
    shape: Shape,
    chosen: bool,
    /// Подписать образец.
    #[props(default)]
    titled: bool,
    onclick: EventHandler<()>,
) -> Element {
    let palette = editor().palette;
    let picture = use_memo(use_reactive!(|(shape,)| {
        let sample = art::sample(&shape, &palette.read());
        let data = BASE64_STANDARD.encode(art::png(&sample));
        format!("data:image/png;base64,{data}")
    }));
    let (width, height) = art::SAMPLE_SIZE;
    rsx! {
        button {
            class: "sample",
            title: "{name}",
            "aria-label": "{name}",
            "aria-pressed": "{chosen}",
            onclick: move |_| onclick.call(()),
            img { src: "{picture}", width: "{width}", height: "{height}", alt: "" }
            if titled {
                span { "{name}" }
            }
        }
    }
}

/// Сохраняет заготовку в библиотеку.
pub fn keep(name: &str, part: Part) {
    let mut editor = editor();
    let library = settings::library();
    let notice = match library.save(name, part) {
        Ok(()) => Notice::Info(format!(
            "{}: «{name}»",
            t("Сохранено в библиотеке", "Saved to the library")
        )),
        Err(error) => Notice::Failure(format!(
            "{}: {error}",
            t(
                "Не удалось сохранить заготовку",
                "Could not save the preset"
            )
        )),
    };
    editor.notice.set(Some(notice));
    editor.library.set(library.items());
}

/// Удаление своей заготовки из библиотеки.
#[component]
pub fn RemoveItem(name: String, item: Item) -> Element {
    let mut editor = editor();
    rsx! {
        IconButton {
            name: format!("{} «{name}»", t("Удалить", "Delete")),
            drawing: icon::RESET,
            onclick: move |()| {
                let library = settings::library();
                if let Err(error) = library.remove(&item) {
                    let message = t("Не удалось удалить заготовку", "Could not delete the preset");
                    let notice = Notice::Failure(format!("{message}: {error}"));
                    editor.notice.set(Some(notice));
                }
                editor.library.set(library.items());
            },
        }
    }
}
