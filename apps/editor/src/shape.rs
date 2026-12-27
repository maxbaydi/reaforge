//! Настройки вида: какие они бывают и поля для них.

use dioxus::prelude::*;
use project::{Paint, Shape, Skin};

use crate::editor::editor;
use crate::fields::{CheckField, SliderField};
use crate::paint::PaintField;
use crate::text::t;

/// Поле вида: где оно лежит и как его показать.
#[derive(Clone, Copy)]
struct Setting {
    /// Имя поля в самом виде.
    field: &'static str,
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
const TIMES: Range = (0.1, 4.0, 0.05);

macro_rules! settings {
    ($kind:ident: $($slot:ident $field:ident $range:ident $russian:literal $english:literal,)*) => {
        vec![$(Setting {
            field: stringify!($field),
            name: t($russian, $english),
            range: $range,
            place: |shape| match shape {
                Shape::$kind(skin) => Some(Slot::$slot(&mut skin.$field)),
                _ => None,
            },
        }),*]
    };
}

/// Настройки вида. Первые — главные, их сколько названо числом; остальные лежат
/// под «Дополнительно».
fn settings_of(shape: &Shape) -> (Vec<Setting>, usize) {
    match shape {
        Shape::Button(_) => (
            settings! { Button:
                Paint face NONE "Цвет кнопки" "Button color",
                Paint ink NONE "Цвет иконок" "Icon color",
                Number radius PIXELS "Скругление" "Corner radius",
                Number glyph_size SHARE "Размер иконки" "Icon size",
                Number inset PIXELS "Отступ от края" "Inset",
                Paint border NONE "Рамка" "Border",
                Number border_width THIN "Толщина рамки" "Border width",
                Number relief SHARE "Объём" "Relief",
                Number shadow THIN "Тень" "Shadow",
                Number stroke THIN "Толщина линий" "Line width",
                Number hover SHARE "Светлее под указателем" "Hover light",
                Number press SHARE "Темнее при нажатии" "Press shade",
                Flag lit_face NONE "Включённая светится целиком" "Lit when on",
                Flag flat_left NONE "Не скруглять слева" "Square left side",
                Flag flat_right NONE "Не скруглять справа" "Square right side",
                Flag flat_top NONE "Не скруглять сверху" "Square top side",
                Flag flat_bottom NONE "Не скруглять снизу" "Square bottom side",
            },
            4,
        ),
        Shape::Fader(_) => (
            settings! { Fader:
                Paint thumb NONE "Движок" "Thumb",
                Paint groove NONE "Жёлоб" "Groove",
                Number radius PIXELS "Скругление" "Corner radius",
                Number thumb_size SHARE "Ширина движка" "Thumb width",
                Number groove_width PIXELS "Ширина жёлоба" "Groove width",
                Number thumb_aspect TIMES "Вытянутость движка" "Thumb length",
                Paint border NONE "Рамка" "Border",
                Paint mark NONE "Черта" "Mark",
                Number relief SHARE "Объём" "Relief",
                Number shadow THIN "Тень" "Shadow",
                Flag filled NONE "Заливка до движка" "Fill up to the thumb",
                Paint fill NONE "Цвет заливки" "Fill color",
                Number fill_width SHARE "Ширина заливки" "Fill width",
            },
            4,
        ),
        Shape::Knob(_) => (
            settings! { Knob:
                Paint body NONE "Корпус" "Body",
                Paint pointer NONE "Указатель" "Pointer",
                Paint lit NONE "Дуга до указателя" "Arc before the pointer",
                Number arc THIN "Толщина дуги" "Arc width",
                Paint unlit NONE "Остальная дуга" "Rest of the arc",
                Number pointer_width THIN "Толщина указателя" "Pointer width",
                Paint border NONE "Рамка" "Border",
                Number relief SHARE "Объём" "Relief",
            },
            4,
        ),
        Shape::Meter(_) => (
            settings! { Meter:
                Paint low NONE "Тихо" "Low",
                Paint mid NONE "Средне" "Middle",
                Paint high NONE "Громко" "High",
                Number segment PIXELS "Сегменты" "Segments",
                Flag ticks NONE "Деления" "Ticks",
                Flag smooth NONE "Плавный переход" "Smooth transition",
                Number mid_at SHARE "Начало средней зоны" "Middle zone start",
                Number high_at SHARE "Начало громкой зоны" "High zone start",
                Paint background NONE "Фон" "Background",
                Number unlit SHARE "Яркость погасшей части" "Unlit brightness",
                Paint armed NONE "Оттенок при записи" "Tint when armed",
                Number segment_gap THIN "Просвет сегментов" "Segment gap",
                Paint tick NONE "Цвет делений" "Tick color",
                Number relief SHARE "Объём" "Relief",
            },
            5,
        ),
        Shape::Row(_) => (
            settings! { Row:
                Paint on NONE "Включено" "On",
                Paint empty NONE "Пусто" "Empty",
                Number radius PIXELS "Скругление" "Corner radius",
                Number gap THIN "Промежуток" "Gap",
                Paint bypass NONE "Обход" "Bypassed",
                Paint offline NONE "Выгружено" "Offline",
                Number hover SHARE "Светлее под указателем" "Hover light",
            },
            4,
        ),
        Shape::Plate(_) => (
            settings! { Plate:
                Paint face NONE "Цвет пластины" "Plate color",
                Number radius PIXELS "Скругление" "Corner radius",
                Number inset PIXELS "Отступ от края" "Inset",
                Paint border NONE "Рамка" "Border",
                Number border_width THIN "Толщина рамки" "Border width",
                Number relief SHARE "Объём" "Relief",
                Flag sunken NONE "Утоплена" "Sunken",
            },
            2,
        ),
        Shape::Item(_) => (
            settings! { Item:
                Number radius PIXELS "Скругление" "Corner radius",
                Number gap THIN "Просвет" "Gap",
                Paint border NONE "Рамка" "Border",
                Number border_width THIN "Толщина рамки" "Border width",
                Number relief SHARE "Объём" "Relief",
                Paint selected NONE "Рамка выделенного" "Selected border",
                Number selected_light SHARE "Осветление выделенного" "Selected lightening",
            },
            4,
        ),
        Shape::Scroll(_) => (
            settings! { Scroll:
                Paint thumb NONE "Ползунок" "Thumb",
                Paint track NONE "Дорожка" "Track",
                Number radius PIXELS "Скругление" "Corner radius",
                Number inset PIXELS "Отступ от края" "Inset",
                Flag arrows NONE "Стрелки" "Arrows",
                Paint ink NONE "Цвет стрелок" "Arrow color",
                Paint border NONE "Рамка" "Border",
                Number border_width THIN "Толщина рамки" "Border width",
                Number relief SHARE "Объём" "Relief",
            },
            5,
        ),
    }
}

/// Настройки быстрого меню: то, что меняют чаще всего.
fn quick_of(shape: &Shape) -> &'static [&'static str] {
    match shape {
        Shape::Button(_) => &["radius", "glyph_size", "relief", "shadow", "ink"],
        Shape::Fader(_) => &["groove", "radius", "thumb_size", "relief", "shadow"],
        Shape::Knob(_) => &["pointer", "lit", "arc", "relief"],
        Shape::Meter(_) => &["mid", "high", "segment", "ticks", "smooth"],
        Shape::Row(_) => &["empty", "radius", "gap"],
        Shape::Plate(_) => &["radius", "inset", "border", "relief"],
        Shape::Item(_) => &["radius", "gap", "relief", "border"],
        Shape::Scroll(_) => &["track", "radius", "inset", "arrows"],
    }
}

/// Рамка без толщины не видна: выбрал цвет — значит, рамка нужна.
fn show_border(shape: &mut Shape) {
    let width = match shape {
        Shape::Button(skin) => &mut skin.border_width,
        Shape::Plate(skin) => &mut skin.border_width,
        Shape::Item(skin) => &mut skin.border_width,
        Shape::Scroll(skin) => &mut skin.border_width,
        Shape::Fader(_) | Shape::Knob(_) | Shape::Meter(_) | Shape::Row(_) => return,
    };
    if *width == 0.0 {
        *width = 1.0;
    }
}

/// Правка вида, которая продолжается, пока поле не потеряло фокус. Вида, которого
/// в теме ещё нет, — вместе с его добавлением.
pub fn change(skin: &Skin, what: &str, edit: impl FnOnce(&mut Shape)) {
    editor().continue_theme(&format!("skin {} {what}", skin.id), |project| {
        let skins = &mut project.art.skins;
        let known = skins.iter().position(|known| known.id == skin.id);
        let at = known.unwrap_or_else(|| {
            skins.push(skin.clone());
            skins.len() - 1
        });
        edit(&mut skins[at].shape);
    });
}

/// Главные настройки вида или остальные.
#[component]
pub fn Settings(skin: Skin, is_main: bool) -> Element {
    let (mut settings, main) = settings_of(&skin.shape);
    let rest = settings.split_off(main);
    let shown = if is_main { settings } else { rest };
    rsx! {
        for setting in shown {
            {field(&skin, setting)}
        }
    }
}

/// Несколько самых нужных настроек.
#[component]
pub fn QuickSettings(skin: Skin) -> Element {
    let (settings, _) = settings_of(&skin.shape);
    let find = |field: &&str| settings.iter().find(|setting| setting.field == *field);
    let shown = quick_of(&skin.shape).iter().filter_map(find);
    rsx! {
        for setting in shown {
            {field(&skin, *setting)}
        }
    }
}

fn field(skin: &Skin, setting: Setting) -> Element {
    let editor = editor();
    let Setting {
        field,
        name,
        range,
        place,
    } = setting;
    let mut shape = skin.shape.clone();
    let skin = skin.clone();
    match place(&mut shape) {
        Some(Slot::Number(value)) => {
            let value = *value;
            let (min, max, step) = range;
            rsx! {
                SliderField { key: "{name}", name, value, min, max, step,
                    onchange: move |value| {
                        change(&skin, field, |shape| {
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
                        change(&skin, field, |shape| {
                            if let Some(Slot::Paint(place)) = place(shape) {
                                *place = value;
                            }
                            if field == "border" {
                                show_border(shape);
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
                        change(&skin, field, |shape| {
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
