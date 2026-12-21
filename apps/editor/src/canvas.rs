//! Холст одной панели и перетаскивание поверх всего окна.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::drag::{Action, Keys, Point};
use crate::editor::editor;
use crate::glyph::SignPicture;
use crate::names;
use crate::stand::{Stand, cursor};

pub fn point(event: &impl InteractionLocation) -> Point {
    let place = event.client_coordinates();
    (place.x as f32, place.y as f32)
}

pub fn is_primary(event: &PointerEvent) -> bool {
    event.trigger_button() == Some(MouseButton::Primary)
}

/// С Shift или Ctrl нажатие добавляет к выделенному.
pub fn adds(event: &PointerEvent) -> bool {
    event.modifiers().shift() || event.modifiers().ctrl()
}

/// Начинает действие над элементом окна: выделение текста и щелчок по панели под
/// ним не срабатывают.
pub fn grab(event: &PointerEvent, action: Action) {
    if is_primary(event) {
        event.prevent_default();
        event.stop_propagation();
        editor().grab(action, point(&*event.data()));
    }
}

/// Одна панель крупно.
#[component]
pub fn Canvas() -> Element {
    let editor = editor();
    let panel = use_memo(move || editor.stage.read().panel);
    let view = editor.view.read();
    rsx! {
        div {
            class: "desk",
            onpointerdown: move |event| {
                if is_primary(&event) {
                    editor.press(point(&*event.data()), adds(&event));
                }
            },
            oncontextmenu: move |event| editor.open_menu_at(&event),
            figure {
                Stand { key: "{panel:?}", panel: panel() }
                figcaption { "{view.width} × {view.height}" }
            }
        }
    }
}

/// Продолжает начатое действие.
pub fn follow(event: &PointerEvent) {
    let mut editor = editor();
    // Пока над окном держат файлы, указатель молчит: раз он движется, их унесли.
    if *editor.files.peek() {
        editor.files.set(false);
        editor.over.set(None);
    }
    if editor.drag.peek().is_none() {
        return;
    }
    // Кнопку могли отпустить за пределами окна.
    if !event.held_buttons().contains(MouseButton::Primary) {
        editor.release();
        return;
    }
    let modifiers = event.modifiers();
    let keys = Keys {
        straight: modifiers.shift(),
        free: modifiers.alt(),
        loose: modifiers.ctrl(),
    };
    editor.drag_to(point(&*event.data()), keys);
}

/// Прозрачный слой поверх окна во время перетаскивания: кнопки и поля, над
/// которыми проходит указатель, на него не отвечают.
#[component]
pub fn Shield() -> Element {
    let editor = editor();
    let cursor = use_memo(move || {
        let drag = editor.drag.read();
        let drag = drag.as_ref()?;
        match &drag.action {
            // Пока указатель на месте, это может быть и щелчок по списку.
            Action::Create(_) if !drag.moved => None,
            Action::Create(_) => Some("copy"),
            Action::Icon(_) => drag.moved.then_some("copy"),
            Action::Move { .. } => Some("move"),
            Action::Resize { grip, .. } | Action::Panel(grip) => Some(cursor(*grip)),
            Action::Marquee => Some("crosshair"),
        }
    });
    let Some(cursor) = cursor() else {
        return rsx! {};
    };
    rsx! {
        div {
            // Иконку принимают сами кнопки: указатель должен до них доходить.
            class: if editor.has_icon() { "shield open" } else { "shield" },
            style: "cursor:{cursor}",
            Ghost {}
        }
    }
}

/// Название нового элемента рядом с указателем.
#[component]
fn Ghost() -> Element {
    let editor = editor();
    let drag = editor.drag.read();
    let Some(drag) = drag.as_ref().filter(|drag| drag.moved) else {
        return rsx! {};
    };
    let (x, y) = drag.pointer;
    let content = match &drag.action {
        Action::Create(new) => rsx! {
            {names::new(editor.panel(), *new)}
        },
        Action::Icon(sign) => rsx! {
            SignPicture { sign: sign.clone() }
        },
        _ => return rsx! {},
    };
    rsx! {
        div { class: "ghost", style: "left:{x}px;top:{y}px", {content} }
    }
}
