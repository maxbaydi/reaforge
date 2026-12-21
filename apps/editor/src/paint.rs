//! Выбор цвета: поле инспектора, вся палитра и строка частых цветов.

use dioxus::prelude::*;
use project::{Paint, Palette, Role};
use theme_io::Color;

use crate::editor::editor;
use crate::fields::Source;
use crate::icon::{ADD, Icon, LESS};
use crate::input::{Input, Kind};
use crate::text::t;

const OPAQUE: u8 = u8::MAX;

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

/// Прозрачность нового цвета: та же, что была, но невидимый цвет становится
/// видимым — иначе выбор ничего бы не поменял.
fn kept_alpha(value: Option<Paint>) -> u8 {
    match value.map(alpha) {
        None | Some(0) => OPAQUE,
        Some(alpha) => alpha,
    }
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
    let palette = editor().palette;
    let mut open = use_signal(|| false);
    let shown = value.map_or_else(|| t("нет", "none").to_owned(), paint_name);
    let color = value.map(|paint| sample(paint, &palette.read()));
    rsx! {
        div { class: source.class(),
            span { "{name}" }
            button {
                class: "swatch",
                "aria-label": "{name}",
                "aria-expanded": "{open}",
                onclick: move |_| open.toggle(),
                i { style: color.map(|color| format!("background:{color}")) }
                "{shown}"
            }
        }
        if open() {
            Colors { value, track, opaque, onchange }
        }
    }
}

/// Вся палитра, свой цвет и прозрачность.
#[component]
fn Colors(
    value: Option<Paint>,
    track: bool,
    opaque: bool,
    onchange: EventHandler<Paint>,
) -> Element {
    let editor = editor();
    let palette = editor.palette.read();
    let kept = kept_alpha(value);
    let keep = move |paint| onchange.call(with_alpha(paint, kept));
    let custom = match value.and_then(|paint| palette.rgba(paint)) {
        Some([r, g, b, _]) => Color::new(r, g, b),
        None => palette.color(Role::Accent),
    };
    let current = value.map_or(OPAQUE, alpha);
    let percent = (f32::from(current) / f32::from(OPAQUE) * 100.0).round();
    rsx! {
        div { class: "colors",
            div { class: "swatches",
                for known in Role::ALL {
                    RoleSwatch { key: "{known:?}", known, value, onchange }
                }
                if track {
                    button {
                        title: t("Цвет трека", "Track color"),
                        "aria-label": t("Цвет трека", "Track color"),
                        style: "background:{TRACK_SAMPLE}",
                        onclick: move |_| {
                            onchange.call(Paint::Track { alpha: OPAQUE });
                            editor.finish();
                        },
                    }
                }
            }
            label { class: "field",
                span { {t("Свой цвет", "Own color")} }
                Input {
                    kind: Kind::Color,
                    name: t("Свой цвет", "Own color"),
                    value: "{custom}",
                    oninput: move |text: String| {
                        if let Ok(color) = text.parse() {
                            keep(Paint::solid(color));
                        }
                    },
                    onchange: move |_| editor.finish(),
                }
            }
            if !opaque {
                label { class: "field",
                    span { {t("Непрозрачность", "Opacity")} " {percent} %" }
                    Input {
                        kind: Kind::Range,
                        name: t("Непрозрачность", "Opacity"),
                        min: "0",
                        max: "{OPAQUE}",
                        value: "{current}",
                        disabled: value.is_none(),
                        oninput: move |text: String| {
                            if let (Some(paint), Ok(alpha)) = (value, text.parse()) {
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

/// Образец цвета палитры: щелчок красит им.
#[component]
fn RoleSwatch(known: Role, value: Option<Paint>, onchange: EventHandler<Paint>) -> Element {
    let editor = editor();
    let color = sample(Paint::role(known), &editor.palette.read());
    rsx! {
        button {
            title: role(known),
            "aria-label": role(known),
            "aria-pressed": "{is_role(value, known)}",
            style: "background:{color}",
            onclick: move |_| {
                onchange.call(with_alpha(Paint::role(known), kept_alpha(value)));
                editor.finish();
            },
        }
    }
}

/// Цвета, которыми красят чаще всего.
const FREQUENT: [Role; 8] = [
    Role::Control,
    Role::PanelSunken,
    Role::TextBright,
    Role::Accent,
    Role::Mute,
    Role::Solo,
    Role::Record,
    Role::Monitor,
];

/// Строка частых цветов, из которой открывается вся палитра.
#[component]
pub fn FrequentColors(
    value: Option<Paint>,
    #[props(default)] track: bool,
    #[props(default)] opaque: bool,
    onchange: EventHandler<Paint>,
) -> Element {
    let mut open = use_signal(|| false);
    let name = t("Все цвета", "All colors");
    rsx! {
        div { class: "swatches frequent",
            for known in FREQUENT {
                RoleSwatch { key: "{known:?}", known, value, onchange }
            }
            button {
                class: "all",
                title: name,
                "aria-label": name,
                "aria-expanded": "{open}",
                onclick: move |_| open.toggle(),
                Icon { drawing: if open() { LESS } else { ADD } }
            }
        }
        if open() {
            Colors { value, track, opaque, onchange }
        }
    }
}
