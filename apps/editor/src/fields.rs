//! Поля инспектора: число, ползунок, выбор, флажок.

use dioxus::prelude::*;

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
    /// Единица измерения рядом с числом.
    #[props(default)]
    unit: Option<&'static str>,
    onchange: EventHandler<f32>,
) -> Element {
    let editor = editor();
    let accept = move |text: String| {
        // Меньше наименьшего число бывает, пока его набирают: «7» перед «770».
        if let Ok(value) = text.parse::<f32>()
            && value >= min
        {
            onchange.call(value.min(max));
        }
    };
    let finish = move |text: String| {
        if text.parse::<f32>().is_ok_and(|value| value < min) {
            onchange.call(min);
        }
        editor.finish();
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
                onchange: finish,
            }
            if let Some(unit) = unit {
                i { "{unit}" }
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
    onchange: EventHandler<String>,
) -> Element {
    let editor = editor();
    rsx! {
        label { class: "field",
            span { "{name}" }
            Input {
                name: "{name}",
                placeholder: "{placeholder}",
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
    let count = options.len();
    rsx! {
        label { class: source.class(),
            span { "{name}" }
            select {
                "aria-label": "{name}",
                onchange: move |event| {
                    // Событие могло опоздать и прийти от поля, которого уже нет:
                    // номера за пределами списка не бывает у своего.
                    if let Ok(index) = event.parsed::<usize>() && index < count {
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
