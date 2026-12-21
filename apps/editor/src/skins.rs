//! Виды: выбор заготовки и точная настройка.

use base64::prelude::{BASE64_STANDARD, Engine};
use catalog::Format;
use dioxus::prelude::*;
use library::{Item, Part};
use project::{Paint, Shape, Skin, suits};

use crate::editor::{Notice, editor};
use crate::fields::{CheckField, PaintField, SliderField};
use crate::icon::{self, IconButton};
use crate::settings;
use crate::text::t;

/// Поле вида: где оно лежит и как его показать.
#[derive(Clone, Copy)]
struct Setting {
    name: &'static str,
    range: Range,
    place: fn(&mut Shape) -> Option<Slot<'_>>,
}

enum Slot<'a> {
    Number(&'a mut f32),
    Paint(&'a mut Paint),
    Flag(&'a mut bool),
}

/// Пределы ползунка и его шаг. Цветам и флажкам они не нужны.
type Range = (f32, f32, f32);
const NONE: Range = (0.0, 0.0, 0.0);
const PIXELS: Range = (0.0, 20.0, 0.5);
const THIN: Range = (0.0, 6.0, 0.1);
const SHARE: Range = (0.0, 1.0, 0.01);
const TIMES: Range = (0.3, 4.0, 0.1);

macro_rules! settings {
    ($kind:ident: $($slot:ident $field:ident $range:ident $russian:literal $english:literal,)*) => {
        vec![$(Setting {
            name: t($russian, $english),
            range: $range,
            place: |shape| match shape {
                Shape::$kind(skin) => Some(Slot::$slot(&mut skin.$field)),
                _ => None,
            },
        }),*]
    };
}

fn settings_of(shape: &Shape) -> Vec<Setting> {
    match shape {
        Shape::Button(_) => settings! { Button:
            Number radius PIXELS "Скругление" "Corner radius",
            Number inset PIXELS "Отступ от края" "Inset",
            Paint face NONE "Цвет кнопки" "Face color",
            Paint ink NONE "Цвет знаков" "Sign colors",
            Paint border NONE "Рамка" "Border",
            Number border_width THIN "Толщина рамки" "Border width",
            Number relief SHARE "Объём" "Relief",
            Number shadow THIN "Тень" "Shadow",
            Number glyph_size SHARE "Размер знака" "Sign size",
            Number stroke THIN "Толщина линий" "Line width",
            Number hover SHARE "Светлее под указателем" "Hover light",
            Number press SHARE "Темнее при нажатии" "Press shade",
            Flag lit_face NONE "Включённая светится целиком" "Lit when on",
        },
        Shape::Fader(_) => settings! { Fader:
            Paint groove NONE "Жёлоб" "Groove",
            Number groove_width PIXELS "Ширина жёлоба" "Groove width",
            Paint thumb NONE "Движок" "Thumb",
            Number thumb_size SHARE "Ширина движка" "Thumb width",
            Number thumb_aspect TIMES "Вытянутость движка" "Thumb length",
            Number radius PIXELS "Скругление" "Corner radius",
            Paint border NONE "Рамка" "Border",
            Paint mark NONE "Черта" "Mark",
            Number relief SHARE "Объём" "Relief",
            Number shadow THIN "Тень" "Shadow",
        },
        Shape::Knob(_) => settings! { Knob:
            Paint body NONE "Корпус" "Body",
            Paint border NONE "Рамка" "Border",
            Paint pointer NONE "Указатель" "Pointer",
            Number pointer_width THIN "Толщина указателя" "Pointer width",
            Number relief SHARE "Объём" "Relief",
            Number arc THIN "Толщина дуги" "Arc width",
            Paint lit NONE "Дуга до указателя" "Arc before the pointer",
            Paint unlit NONE "Остальная дуга" "Rest of the arc",
        },
        Shape::Meter(_) => settings! { Meter:
            Paint low NONE "Тихо" "Low",
            Paint mid NONE "Средне" "Middle",
            Paint high NONE "Громко" "High",
            Number mid_at SHARE "Начало средней зоны" "Middle zone start",
            Number high_at SHARE "Начало громкой зоны" "High zone start",
            Flag smooth NONE "Плавный переход" "Smooth transition",
            Paint background NONE "Фон" "Background",
            Number unlit SHARE "Яркость погасшей части" "Unlit brightness",
            Paint armed NONE "Оттенок при записи" "Tint when armed",
        },
        Shape::Row(_) => settings! { Row:
            Number radius PIXELS "Скругление" "Corner radius",
            Number gap THIN "Промежуток" "Gap",
            Paint on NONE "Включено" "On",
            Paint bypass NONE "Обход" "Bypassed",
            Paint offline NONE "Выгружено" "Offline",
            Paint empty NONE "Пусто" "Empty",
            Number hover SHARE "Светлее под указателем" "Hover light",
        },
        Shape::Plate(_) => settings! { Plate:
            Paint face NONE "Цвет пластины" "Plate color",
            Number radius PIXELS "Скругление" "Corner radius",
            Number inset PIXELS "Отступ от края" "Inset",
            Paint border NONE "Рамка" "Border",
            Number border_width THIN "Толщина рамки" "Border width",
            Number relief SHARE "Объём" "Relief",
            Flag sunken NONE "Утоплена" "Sunken",
        },
    }
}

fn is_same_kind(a: &Shape, b: &Shape) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

/// Правка вида, которая продолжается, пока поле не потеряло фокус.
fn change(id: &str, what: &str, edit: impl FnOnce(&mut Shape)) {
    editor().continue_theme(&format!("skin {id} {what}"), |project| {
        let mut skins = project.art.skins.iter_mut();
        if let Some(skin) = skins.find(|skin| skin.id == id) {
            edit(&mut skin.shape);
        }
    });
}

/// Вид, которым рисуются эти картинки.
#[component]
pub fn SkinSection(format: Format, images: Vec<String>) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    let Some(skin) = editing::skin_for(project, &images[0], format) else {
        let hint = match format {
            Format::Backdrop => t(
                "Вид даст фону цвет, скругление и объём.",
                "A look gives the background color, round corners and relief.",
            ),
            _ => t(
                "Для этих картинок в теме нет вида — действует встроенный.",
                "The theme has no look for these images. The default one is used.",
            ),
        };
        return rsx! {
            section {
                p { class: "hint", {hint} }
                button { class: "add", onclick: move |_| add_skin(&images, format),
                    {t("Добавить вид", "Add a look")}
                }
            }
        };
    };
    let separate = move |_| {
        editor.change(|project| {
            editing::own_skin(project, &images, format);
        });
    };
    rsx! {
        SkinEditor { key: "{skin.id}", skin: skin.clone(),
            button { onclick: separate,
                title: t(
                    "Создать копию вида только для выбранного",
                    "Make a copy of the look for the selection only",
                ),
                {t("Сделать отдельным", "Make separate")}
            }
        }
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
        if let Some(skin) = shown {
            SkinEditor { key: "{skin.id}", skin: skin.clone() }
        }
    }
}

/// Заготовки и все настройки одного вида.
#[component]
fn SkinEditor(skin: Skin, children: Element) -> Element {
    let editor = editor();
    let id = skin.id.clone();
    let document = editor.document.read();
    let mut same_kind = document.project().art.skins.iter();
    let first = same_kind.find(|known| is_same_kind(&known.shape, &skin.shape));
    // Первый вид рода — общий: картинки без своего вида рисуются им. Пластины
    // общими не бывают.
    let is_plate = matches!(skin.shape, Shape::Plate(_));
    let is_common = !is_plate && first.is_some_and(|first| first.id == id);
    let library = editor.library.read();
    let presets: Vec<Item> = library
        .iter()
        .filter(|item| matches!(&item.part, Part::Skin(shape) if is_same_kind(shape, &skin.shape)))
        .cloned()
        .collect();
    let save = {
        let skin = skin.clone();
        move |_| keep(&skin.id, Part::Skin(skin.shape.clone()))
    };
    let remove = {
        let id = id.clone();
        move |()| editor.change(|project| editing::remove_skin(project, &id))
    };
    rsx! {
        section {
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
            Rename { key: "{id}", id: id.clone() }
            if is_common {
                p { class: "hint",
                    {t(
                        "Общий: так рисуется всё, чему не выбран другой вид.",
                        "Common: everything without a look of its own is drawn this way.",
                    )}
                }
            }
            div { class: "samples",
                for item in presets {
                    Preset { key: "{item.names.0}{item.is_own()}", id: id.clone(), item, current: skin.shape.clone() }
                }
            }
            div { class: "choices",
                {children}
                button { onclick: save, {t("Сохранить в библиотеку", "Save to the library")} }
            }
        }
        section {
            for setting in settings_of(&skin.shape) {
                {field(&id, &skin.shape, setting)}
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
            input {
                r#type: "text",
                "aria-label": name,
                value: "{shown}",
                onchange: move |event| {
                    editor
                        .change(|project| {
                            editing::rename_skin(project, &id, &event.value());
                        });
                },
            }
        }
    }
}

fn field(id: &str, shape: &Shape, setting: Setting) -> Element {
    let editor = editor();
    let Setting { name, range, place } = setting;
    let mut shape = shape.clone();
    let id = id.to_owned();
    match place(&mut shape) {
        Some(Slot::Number(value)) => {
            let value = *value;
            let (min, max, step) = range;
            rsx! {
                SliderField { key: "{name}", name, value, min, max, step,
                    onchange: move |value| {
                        change(&id, name, |shape| {
                            if let Some(Slot::Number(place)) = place(shape) {
                                *place = value;
                            }
                        });
                    },
                }
            }
        }
        Some(Slot::Paint(value)) => {
            let value = Some(*value);
            rsx! {
                PaintField { key: "{name}", name, value,
                    onchange: move |value| {
                        change(&id, name, |shape| {
                            if let Some(Slot::Paint(place)) = place(shape) {
                                *place = value;
                            }
                        });
                    },
                }
            }
        }
        Some(Slot::Flag(value)) => {
            let value = *value;
            rsx! {
                CheckField { key: "{name}", name, value,
                    onchange: move |value| {
                        change(&id, name, |shape| {
                            if let Some(Slot::Flag(place)) = place(shape) {
                                *place = value;
                            }
                        });
                        editor.finish();
                    },
                }
            }
        }
        None => rsx! {},
    }
}

/// Заготовка из библиотеки: щелчок заменяет настройки вида.
#[component]
fn Preset(id: String, item: Item, current: Shape) -> Element {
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
                chosen: shape == current,
                onclick: move |()| {
                    change(&id, "preset", |known| *known = shape.clone());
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
fn Sample(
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
