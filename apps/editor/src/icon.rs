//! Значки кнопок редактора.

use dioxus::prelude::*;

/// Рисунки на поле 16×16. Направления получаются поворотом.
pub const ALIGN_EDGE: &str = "M2.5 2v12M5 4.5h8v3H5zM5 9h5v3H5z";
pub const ALIGN_CENTER: &str = "M8 1.5v2.5M8 7v2M8 12v2.5M3.5 4h9v3h-9zM5.5 9h5v3h-5z";
pub const DISTRIBUTE: &str = "M2 2v12M14 2v12M6 4.5h4v7H6z";
pub const ROW: &str = "M1.5 5h3v6h-3zM6.5 5h3v6h-3zM11.5 5h3v6h-3z";
pub const UNGROUP: &str = "M2 6h4v4H2zM10 6h4v4h-4zM8 2v2.5M8 6.75v2.5M8 11.5V14";
pub const RAISE: &str = "M8 13V4M4 8l4-4 4 4";
pub const RAISE_TOP: &str = "M8 14V6M4 10l4-4 4 4M3 2.5h10";
pub const COPY: &str = "M5.5 5.5h8v8h-8zM10.5 5.5v-3h-8v8h3";
pub const REMOVE: &str = "M2.5 4.5h11M6 4V2.5h4V4M4 4.5l.7 9h6.6l.7-9M6.7 7v4M9.3 7v4";
pub const UNDO: &str = "M6 3L2.5 6.5 6 10M3 6.5h6.5a3.5 3.5 0 0 1 0 7H7";
pub const RESET: &str = "M4.5 4.5l7 7M11.5 4.5l-7 7";
pub const RENAME: &str = "M3 13l.7-3L11 2.7l2.3 2.3L6 12.3zM9.5 4.2l2.3 2.3";
pub const PIPETTE: &str = "M9.2 4.8l2 2L5.5 12.5 3 13.2l.7-2.7zM8 3.6l4.4 4.4M10.4 5.6L12.6 3.4";
pub const ADD: &str = "M8 3v10M3 8h10";
pub const LESS: &str = "M3 8h10";

#[component]
pub fn Icon(
    drawing: &'static str,
    /// Поворот по часовой стрелке, в градусах.
    #[props(default)]
    turn: i32,
    #[props(default)] mirrored: bool,
) -> Element {
    let flip = if mirrored { -1 } else { 1 };
    rsx! {
        svg {
            class: "icon",
            view_box: "0 0 16 16",
            "aria-hidden": "true",
            style: "transform:rotate({turn}deg) scaleX({flip})",
            path { d: drawing }
        }
    }
}

/// Кнопка со значком; название видно в подсказке.
#[component]
pub fn IconButton(
    name: String,
    drawing: &'static str,
    #[props(default)] turn: i32,
    #[props(default)] mirrored: bool,
    #[props(default)] disabled: bool,
    onclick: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: "tool",
            title: "{name}",
            "aria-label": "{name}",
            disabled,
            onclick: move |_| onclick.call(()),
            Icon { drawing, turn, mirrored }
        }
    }
}
