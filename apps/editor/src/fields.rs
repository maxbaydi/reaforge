//! Поля инспектора: число, ползунок, выбор, флажок, цвет.

use dioxus::prelude::*;
use theme_io::Color;

use crate::editor::editor;
use crate::input::{Input, Kind};
use crate::text::t;

/// Откуда взято значение в поле.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    #[default]
    Own,
    /// Его задаёт правило, которое сейчас действует.
    Rule,
    /// Значения здесь нет: поле показывает то, что действует без него.
    Inherited,
}

impl Source {
    pub fn class(self) -> &'static str {
        match self {
            Self::Own => "field",
            Self::Rule => "field ruled",
            Self::Inherited => "field inherited",
        }
    }
}

#[component]
pub fn NumberField(
    name: String,
    value: Option<f32>,
    #[props(default = 1.0)] step: f32,
    #[props(default)] source: Source,
    onchange: EventHandler<f32>,
) -> Element {
    let editor = editor();
    let shown = value.map_or_else(String::new, |value| {
        // Двух знаков хватает и для долей; хвост вроде 0.30000001 не нужен.
        let rounded = (value * 100.0).round() / 100.0;
        rounded.to_string()
    });
    rsx! {
        label { class: source.class(),
            span { "{name}" }
            Input {
                kind: Kind::Number,
                name: "{name}",
                step: "{step}",
                placeholder: "0",
                value: shown,
                oninput: move |text: String| {
                    if let Ok(value) = text.parse() {
                        onchange.call(value);
                    }
                },
                onchange: move |_| editor.finish(),
            }
        }
    }
}

/// Число в известных пределах: ползунок и точное значение.
#[component]
pub fn SliderField(
    name: String,
    value: f32,
    min: f32,
    max: f32,
    #[props(default = 1.0)] step: f32,
    onchange: EventHandler<f32>,
) -> Element {
    let editor = editor();
    let accept = move |text: String| {
        if let Ok(value) = text.parse::<f32>() {
            onchange.call(value.clamp(min, max));
        }
    };
    let slider = t("ползунок", "slider");
    rsx! {
        div { class: "slider",
            span { "{name}" }
            Input {
                kind: Kind::Range,
                name: "{name}, {slider}",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                oninput: accept,
                onchange: move |_| editor.finish(),
            }
            Input {
                kind: Kind::Number,
                name: "{name}",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                oninput: accept,
                onchange: move |_| editor.finish(),
            }
        }
    }
}

/// Кнопка-переключатель.
#[component]
pub fn Choice(
    name: String,
    chosen: bool,
    #[props(default)] disabled: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button { "aria-pressed": "{chosen}", disabled, onclick, "{name}" }
    }
}

#[component]
pub fn CheckField(
    name: String,
    value: bool,
    #[props(default)] source: Source,
    onchange: EventHandler<bool>,
) -> Element {
    rsx! {
        label { class: source.class(),
            span { "{name}" }
            input {
                r#type: "checkbox",
                "aria-label": "{name}",
                checked: value,
                onchange: move |event| onchange.call(event.checked()),
            }
        }
    }
}

#[component]
pub fn TextField(
    name: String,
    value: String,
    #[props(default)] placeholder: String,
    /// Список подсказок: имя элемента `datalist`.
    #[props(default)]
    list: Option<&'static str>,
    onchange: EventHandler<String>,
) -> Element {
    let editor = editor();
    rsx! {
        label { class: "field",
            span { "{name}" }
            Input {
                name: "{name}",
                placeholder: "{placeholder}",
                list,
                value,
                oninput: onchange,
                onchange: move |_| editor.finish(),
            }
        }
    }
}

/// Выбор из списка по номеру варианта.
#[component]
pub fn SelectField(
    name: String,
    options: Vec<String>,
    /// `None` — значения нет среди вариантов.
    chosen: Option<usize>,
    #[props(default)] source: Source,
    onchange: EventHandler<usize>,
) -> Element {
    rsx! {
        label { class: source.class(),
            span { "{name}" }
            select {
                "aria-label": "{name}",
                onchange: move |event| {
                    if let Ok(index) = event.parsed::<usize>() {
                        onchange.call(index);
                    }
                },
                if chosen.is_none() {
                    option { value: "", selected: true, "—" }
                }
                for (index , option) in options.iter().enumerate() {
                    option {
                        key: "{index}",
                        value: "{index}",
                        selected: chosen == Some(index),
                        "{option}"
                    }
                }
            }
        }
    }
}

/// Цвет палитры: сам себе образец.
#[component]
pub fn ColorField(name: String, value: Color, onchange: EventHandler<Color>) -> Element {
    let editor = editor();
    rsx! {
        label { class: "field color",
            span { "{name}" }
            Input {
                kind: Kind::Color,
                name: "{name}",
                value: "{value}",
                oninput: move |text: String| {
                    if let Ok(color) = text.parse() {
                        onchange.call(color);
                    }
                },
                onchange: move |_| editor.finish(),
            }
        }
    }
}
