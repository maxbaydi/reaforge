//! Поля инспектора: число, ползунок, выбор, флажок, цвет.

use dioxus::prelude::*;
use project::{Paint, Palette, Role};
use theme_io::Color;

use crate::editor::editor;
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
    fn class(self) -> &'static str {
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
            input {
                r#type: "number",
                "aria-label": "{name}",
                step: "{step}",
                placeholder: "0",
                value: "{shown}",
                oninput: move |event| {
                    if let Ok(value) = event.parsed::<f32>() {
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
    let accept = move |event: FormEvent| {
        if let Ok(value) = event.parsed::<f32>() {
            onchange.call(value.clamp(min, max));
        }
    };
    let slider = t("ползунок", "slider");
    rsx! {
        div { class: "slider",
            span { "{name}" }
            input {
                r#type: "range",
                "aria-label": "{name}, {slider}",
                min: "{min}",
                max: "{max}",
                step: "{step}",
                value: "{value}",
                oninput: accept,
                onchange: move |_| editor.finish(),
            }
            input {
                r#type: "number",
                "aria-label": "{name}",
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
            input {
                r#type: "text",
                "aria-label": "{name}",
                placeholder: "{placeholder}",
                list,
                value: "{value}",
                oninput: move |event| onchange.call(event.value()),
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

/// Название цвета палитры.
pub fn role(role: Role) -> &'static str {
    match role {
        Role::Ground => t("Основа", "Ground"),
        Role::Panel => t("Панель", "Panel"),
        Role::PanelRaised => t("Панель выше", "Raised panel"),
        Role::PanelSunken => t("Панель ниже", "Sunken panel"),
        Role::Selected => t("Выделение", "Selection"),
        Role::Line => t("Линии", "Lines"),
        Role::Field => t("Поля", "Fields"),
        Role::Control => t("Кнопки", "Controls"),
        Role::Text => t("Текст", "Text"),
        Role::TextQuiet => t("Тихий текст", "Quiet text"),
        Role::TextBright => t("Яркий текст", "Bright text"),
        Role::Accent => t("Акцент", "Accent"),
        Role::Mute => t("Мьют", "Mute"),
        Role::Solo => t("Соло", "Solo"),
        Role::Record => t("Запись", "Record"),
        Role::Monitor => t("Мониторинг", "Monitoring"),
        Role::Effects => t("Эффекты", "Effects"),
        Role::Automation => t("Автоматизация", "Automation"),
        Role::MeterLow => t("Индикатор: тихо", "Meter: low"),
        Role::MeterMid => t("Индикатор: средне", "Meter: mid"),
        Role::MeterHigh => t("Индикатор: громко", "Meter: high"),
    }
}

/// Цвет палитры: сам себе образец.
#[component]
pub fn ColorField(name: String, value: Color, onchange: EventHandler<Color>) -> Element {
    let editor = editor();
    rsx! {
        label { class: "field color",
            span { "{name}" }
            input {
                r#type: "color",
                "aria-label": "{name}",
                value: "{value}",
                oninput: move |event| {
                    if let Ok(color) = event.value().parse() {
                        onchange.call(color);
                    }
                },
                onchange: move |_| editor.finish(),
            }
        }
    }
}

fn alpha(paint: Paint) -> u8 {
    match paint {
        Paint::Fixed { alpha, .. } | Paint::Role { alpha, .. } | Paint::Track { alpha } => alpha,
    }
}

fn with_alpha(paint: Paint, alpha: u8) -> Paint {
    match paint {
        Paint::Fixed { color, .. } => Paint::Fixed { color, alpha },
        Paint::Role { role, .. } => Paint::Role { role, alpha },
        Paint::Track { .. } => Paint::Track { alpha },
    }
}

/// Цвет трека выбирает пользователь REAPER; в образце он показан этим.
const TRACK_SAMPLE: &str = "conic-gradient(#d95757, #d9b957, #6fb36f, #5a9fd9, #a06fd9, #d95757)";

fn sample(paint: Paint, palette: &Palette) -> String {
    match palette.rgba(paint) {
        Some([r, g, b, a]) => format!("rgb({r} {g} {b} / {})", f32::from(a) / 255.0),
        None => TRACK_SAMPLE.into(),
    }
}

fn paint_name(paint: Paint) -> String {
    match paint {
        Paint::Fixed { color, .. } => color.to_string(),
        Paint::Role { role: known, .. } => role(known).to_owned(),
        Paint::Track { .. } => t("Цвет трека", "Track color").to_owned(),
    }
}

fn is_role(paint: Option<Paint>, expected: Role) -> bool {
    matches!(paint, Some(Paint::Role { role, .. }) if role == expected)
}

/// Цвет: из палитры, цвет трека или свой, с прозрачностью.
#[component]
pub fn PaintField(
    name: String,
    value: Option<Paint>,
    /// Цвет трека бывает только у элементов панелей треков.
    #[props(default)]
    track: bool,
    /// Прозрачность здесь не действует.
    #[props(default)]
    opaque: bool,
    #[props(default)] source: Source,
    onchange: EventHandler<Paint>,
) -> Element {
    const OPAQUE: u8 = u8::MAX;
    let editor = editor();
    let mut open = use_signal(|| false);
    let palette = editor.palette.read();
    let shown = value.map_or_else(|| t("нет", "none").to_owned(), paint_name);
    let current = alpha(value.unwrap_or(Paint::role(Role::Text)));
    let keep = move |paint| onchange.call(with_alpha(paint, current));
    let custom = match value.and_then(|paint| palette.rgba(paint)) {
        Some([r, g, b, _]) => Color::new(r, g, b),
        None => palette.color(Role::Accent),
    };
    let percent = (f32::from(current) / f32::from(OPAQUE) * 100.0).round();
    rsx! {
        div { class: source.class(),
            span { "{name}" }
            button {
                class: "swatch",
                "aria-label": "{name}",
                "aria-expanded": "{open}",
                onclick: move |_| open.toggle(),
                i { style: match value {
                    Some(paint) => format!("background:{}", sample(paint, &palette)),
                    None => String::new(),
                } }
                "{shown}"
            }
        }
        if open() {
            div { class: "colors",
                div { class: "swatches",
                    for (known , is_chosen) in Role::ALL.map(|known| (known, is_role(value, known))) {
                        button {
                            key: "{known:?}",
                            title: role(known),
                            "aria-label": role(known),
                            "aria-pressed": "{is_chosen}",
                            style: "background:{sample(Paint::role(known), &palette)}",
                            onclick: move |_| {
                                keep(Paint::role(known));
                                editor.finish();
                            },
                        }
                    }
                    if track {
                        button {
                            title: t("Цвет трека", "Track color"),
                            "aria-label": t("Цвет трека", "Track color"),
                            style: "background:{TRACK_SAMPLE}",
                            onclick: move |_| {
                                keep(Paint::Track { alpha: OPAQUE });
                                editor.finish();
                            },
                        }
                    }
                }
                label { class: "field",
                    span { {t("Свой цвет", "Own color")} }
                    input {
                        r#type: "color",
                        "aria-label": t("Свой цвет", "Own color"),
                        value: "{custom}",
                        oninput: move |event| {
                            if let Ok(color) = event.value().parse() {
                                keep(Paint::solid(color));
                            }
                        },
                        onchange: move |_| editor.finish(),
                    }
                }
                if !opaque {
                    label { class: "field",
                        span { {t("Непрозрачность", "Opacity")} " {percent} %" }
                        input {
                            r#type: "range",
                            "aria-label": t("Непрозрачность", "Opacity"),
                            min: "0",
                            max: "255",
                            value: "{current}",
                            disabled: value.is_none(),
                            oninput: move |event| {
                                if let (Some(paint), Ok(alpha)) = (value, event.parsed::<u8>()) {
                                    onchange.call(with_alpha(paint, alpha));
                                }
                            },
                            onchange: move |_| editor.finish(),
                        }
                    }
                }
            }
        }
    }
}
