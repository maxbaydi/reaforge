//! Одно свойство в инспекторе: значение, его источник и поле для правки.

use catalog::{Property, Unit};
use dioxus::prelude::*;
use editing::{Hold, Target};
use project::{Flow, Style, Value};

use crate::editor::editor;
use crate::fields::{CheckField, NumberField, SelectField, Source};
use crate::font::FontRows;
use crate::icon::{self, IconButton};
use crate::names;
use crate::paint::PaintField;
use crate::text::t;

/// Значение свойства и его источник.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    value: Option<Value>,
    source: Source,
}

impl Shown {
    pub fn new(
        style: &Style,
        view: &editing::View,
        rule: Option<usize>,
        property: Property,
    ) -> Self {
        let Some(rule) = rule else {
            let source = match editing::origin(style, view, property) {
                Some(_) => Source::Rule,
                None => Source::Own,
            };
            return Self {
                value: editing::read(style, view, property),
                source,
            };
        };
        let own = style.rules[rule].set.get(&property);
        Self {
            value: own.or_else(|| style.props.get(&property)).copied(),
            source: if own.is_some() {
                Source::Own
            } else {
                Source::Inherited
            },
        }
    }
}

/// Куда сейчас пишет инспектор.
pub fn target() -> Target {
    let rule = *editor().rule.peek();
    rule.map_or(Target::Visible, Target::Rule)
}

/// Правка свойства, которая продолжается до потери полем фокуса.
fn set(id: &str, property: Property, value: Value) {
    let editor = editor();
    let view = editor.view.peek().clone();
    let action = format!("{id} {property:?}");
    editor.continue_design(&action, |design| {
        if let Some(style) = editing::style_mut(design, id) {
            editing::write(style, &view, target(), property, value);
        }
    });
}

/// То же одним щелчком.
fn set_once(id: &str, property: Property, value: Value) {
    set(id, property, value);
    editor().finish();
}

#[component]
pub fn PropertyRow(
    id: String,
    property: Property,
    /// Элемент лежит в группе: место назначает она.
    is_inside: bool,
    is_track: bool,
    shown: Shown,
) -> Element {
    let editor = editor();
    let is_picture = {
        let design = editor.design();
        let mut elements = design.elements.iter();
        elements.any(|element| element.id == id && element.is_picture())
    };
    let name = match (property, id.is_empty()) {
        // Рисунок цвет не закрывает, а перекрашивает.
        (Property::Background, _) if is_picture => t("Подкрасить", "Dye"),
        // У панели это её базовый размер: на нём записаны места элементов.
        (Property::Width, true) => t("Базовая ширина", "Base width"),
        (Property::Height, true) => t("Базовая высота", "Base height"),
        (Property::X, _) if is_inside => t("Сдвиг по X", "X offset"),
        (Property::Y, _) if is_inside => t("Сдвиг по Y", "Y offset"),
        _ => names::property(property),
    };
    let source = shown.source;
    let number = match shown.value {
        Some(Value::Number(number)) => Some(number),
        _ => None,
    };
    let can_reset = shown.value.is_some() && source != Source::Inherited;
    let write = {
        let id = id.clone();
        move |value: Value| set(&id, property, value)
    };
    let choose = {
        let id = id.clone();
        move |value: f32| set_once(&id, property, Value::Number(value))
    };
    let field = match property.unit() {
        Unit::Flag => {
            let id = id.clone();
            // Элемент виден, а растягивается только по просьбе.
            let default = property == Property::Visible;
            rsx! {
                CheckField {
                    name,
                    source,
                    value: match shown.value {
                        Some(Value::Flag(flag)) => flag,
                        _ => default,
                    },
                    onchange: move |flag| set_once(&id, property, Value::Flag(flag)),
                }
            }
        }
        Unit::Paint => rsx! {
            PaintField {
                name,
                source,
                track: is_track,
                value: match shown.value {
                    Some(Value::Paint(paint)) => Some(paint),
                    _ => None,
                },
                onchange: move |paint| write(Value::Paint(paint)),
            }
        },
        Unit::Factor | Unit::Mode if property != Property::Grow => {
            let options = options(property);
            let values: Vec<f32> = options.iter().map(|(value, _)| *value).collect();
            // Не заданное свойство REAPER считает нулём.
            let current = number.unwrap_or_default();
            rsx! {
                SelectField {
                    name,
                    source,
                    options: options.iter().map(|(_, name)| (*name).to_owned()).collect::<Vec<_>>(),
                    chosen: values.iter().position(|value| *value == current),
                    onchange: move |index: usize| choose(values[index]),
                }
            }
        }
        _ => rsx! {
            NumberField {
                name,
                source,
                value: number,
                onchange: move |value| write(Value::Number(value)),
            }
        },
    };
    let reset = rsx! {
        if can_reset {
            IconButton {
                name: t("Убрать значение", "Clear the value"),
                drawing: icon::RESET,
                onclick: {
                    let id = id.clone();
                    move |()| {
                        let view = editor.view.peek().clone();
                        editor.change_design(|design| {
                            if let Some(style) = editing::style_mut(design, &id) {
                                editing::clear(style, &view, target(), property);
                            }
                        });
                    }
                },
            }
        }
    };
    if property.unit() == Unit::Font {
        return rsx! {
            FontRows { id, source, {reset} }
        };
    }
    rsx! {
        div { class: "property", "data-property": "{property:?}",
            {field}
            {reset}
        }
    }
}

/// Варианты свойства: значение и название.
fn options(property: Property) -> Vec<(f32, &'static str)> {
    match property {
        Property::Knob => vec![
            (0.0, t("По форме места", "By shape")),
            (-1.0, t("Фейдер", "Fader")),
            (1.0, t("Ручка", "Knob")),
        ],
        Property::ShowParameters | Property::ShowEffects | Property::ShowSends => vec![
            (0.0, t("Как в REAPER", "As in REAPER")),
            (1.0, t("Показать", "Show")),
            (-1.0, t("Скрыть", "Hide")),
        ],
        Property::Marks => vec![
            (0.0, t("Нет", "None")),
            (-1.0, t("Слева", "Left")),
            (1.0, t("Справа", "Right")),
        ],
        Property::ChannelFit => vec![
            (0.0, t("Обычное", "Default")),
            (1.0, t("По центру", "Centered")),
            (-1.0, t("Равные каналы", "Even channels")),
            (-2.0, t("Во всю ширину", "Full width")),
        ],
        _ => vec![
            (0.0, t("К началу", "Start")),
            (0.5, t("По центру", "Center")),
            (1.0, t("К концу", "End")),
        ],
    }
}

/// К чему элемент прижат, когда панель меняет размер.
#[component]
pub fn HoldField(id: String, area: walter::Area, flow: Flow, hold: Option<Hold>) -> Element {
    let editor = editor();
    let name = match flow {
        Flow::Row => t("По ширине", "Horizontally"),
        Flow::Column => t("По высоте", "Vertically"),
    };
    let options = Hold::ALL.map(|hold| match (hold, flow) {
        (Hold::Start, Flow::Row) => t("Прижат слева", "Left"),
        (Hold::Start, Flow::Column) => t("Прижат сверху", "Top"),
        (Hold::Middle, _) => t("По центру", "Center"),
        (Hold::End, Flow::Row) => t("Прижат справа", "Right"),
        (Hold::End, Flow::Column) => t("Прижат снизу", "Bottom"),
        (Hold::Both, _) => t("Растягивается", "Stretch"),
    });
    rsx! {
        div { class: "property",
            SelectField {
                name,
                options: options.map(str::to_owned).to_vec(),
                chosen: hold.and_then(|hold| Hold::ALL.iter().position(|known| *known == hold)),
                onchange: move |index: usize| {
                    let view = editor.view.peek().clone();
                    editor.change_design(|design| {
                        editing::attach(design, &id, area, &view, flow, Hold::ALL[index]);
                    });
                },
            }
        }
    }
}
