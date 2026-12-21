//! Холст: панель, рамка выделения, направляющие и работа мышью.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use editing::{Edge, Grip, Side};
use preview::PanelView;
use walter::Area;

use crate::drag::{Action, Keys, Point};
use crate::editor::{Compiled, editor};
use crate::names;
use crate::text::t;

/// Сторона, на которой хватает места маркеру посередине, в точках экрана.
const ROOMY: f32 = 32.0;

fn point(event: &PointerEvent) -> Point {
    let place = event.client_coordinates();
    (place.x as f32, place.y as f32)
}

fn is_primary(event: &PointerEvent) -> bool {
    event.trigger_button() == Some(MouseButton::Primary)
}

/// Начинает действие над элементом окна: выделение текста и щелчок по панели под
/// ним не срабатывают.
pub fn grab(event: &PointerEvent, action: Action) {
    if is_primary(event) {
        event.prevent_default();
        event.stop_propagation();
        editor().grab(action, point(event));
    }
}

#[component]
pub fn Canvas() -> Element {
    let editor = editor();
    let (board, gallery) = (editor.board.read(), editor.gallery.read());
    let (Ok(Compiled(board)), Ok(gallery)) = (board.as_ref(), gallery.as_ref()) else {
        return rsx! {};
    };
    let stage = editor.stage.read();
    let view = editor.view.read();
    let zoom = f32::from(stage.zoom);
    let scale = zoom * stage.scale.factor();
    let has_width = stage.limits().width.is_some();
    let mut frame = editor.frame;
    rsx! {
        div { class: "desk", onpointerdown: move |event| {
                if is_primary(&event) {
                    editor.press(point(&event), event.modifiers().shift() || event.modifiers().ctrl());
                }
            },
            figure {
                div {
                    class: "board",
                    style: "width:{view.width * scale}px;height:{view.height * scale}px",
                    onmounted: move |event| frame.set(Some(event.data())),
                    div { class: "zoomed", style: "zoom:{zoom}",
                        PanelView {
                            panel: board.panel(),
                            scale: board.scale(),
                            width: view.width,
                            height: view.height,
                            pieces: editor.pieces.read().clone(),
                            fonts: editor.fonts.read().clone(),
                            gallery: gallery.clone(),
                            flags: view.flags.clone(),
                        }
                    }
                    Marks { scale }
                    if has_width {
                        div {
                            class: "edge vertical",
                            title: t("Ширина панели", "Panel width"),
                            onpointerdown: |event| {
                                grab(&event, Action::Panel(Grip::new(Side::End, Side::Middle)))
                            },
                        }
                    }
                    div {
                        class: "edge horizontal",
                        title: t("Высота панели", "Panel height"),
                        onpointerdown: |event| {
                            grab(&event, Action::Panel(Grip::new(Side::Middle, Side::End)))
                        },
                    }
                }
                figcaption { "{view.width} × {view.height}" }
            }
        }
    }
}

fn place(area: Area, scale: f32) -> String {
    format!(
        "left:{}px;top:{}px;width:{}px;height:{}px",
        area.left * scale,
        area.top * scale,
        (area.right - area.left) * scale,
        (area.bottom - area.top) * scale,
    )
}

/// Всё, что редактор рисует поверх панели.
#[component]
fn Marks(scale: f32) -> Element {
    let editor = editor();
    let areas = editor.areas.read();
    let selection = editor.selection.read();
    let drag = editor.drag.read();
    let is_moving = drag.as_ref().is_some_and(|drag| drag.moved);
    let selected = selection
        .iter()
        .filter_map(|id| Some((id.clone(), areas.get(id)?)));
    let selected: Vec<_> = selected.collect();
    let single = match selected.as_slice() {
        [(id, area)] if !is_moving => Some((id.clone(), *area)),
        _ => None,
    };
    let home = drag.as_ref().and_then(|drag| drag.home.as_ref());
    let home = home.and_then(|(home, _)| areas.get(home));
    let marquee = drag.as_ref().and_then(|drag| drag.marquee());
    let lines = drag.as_ref().map_or(&[][..], |drag| &drag.lines);
    rsx! {
        if let Some(home) = home {
            div { class: "mark home", style: place(home, scale) }
        }
        for (id , area) in selected {
            div {
                key: "{id}",
                class: "mark",
                "data-selected": "{id}",
                style: place(area, scale),
            }
        }
        if let Some((id, area)) = single {
            Handles { id, area, scale }
        }
        for (index , line) in lines.iter().enumerate() {
            div {
                key: "{index}",
                class: if line.edge.is_vertical_line() { "guide vertical" } else { "guide horizontal" },
                style: match line.edge {
                    Edge::Left | Edge::CenterX | Edge::Right => {
                        format!("left:{}px", line.at * scale)
                    }
                    Edge::Top | Edge::CenterY | Edge::Bottom => format!("top:{}px", line.at * scale),
                },
            }
        }
        if let Some(area) = marquee {
            div { class: "marquee", style: place(area, scale) }
        }
    }
}

/// Маркеры размера вокруг единственного выделенного элемента.
#[component]
fn Handles(id: String, area: Area, scale: f32) -> Element {
    let editor = editor();
    let design = editor.design();
    let is_group = design.groups.iter().any(|group| group.id == id);
    let (wide, tall) = editing::resizable(&design, &id, &editor.view.read());
    // Размер группы задаётся в инспекторе: рамка на холсте обводит содержимое.
    let size = (
        (area.right - area.left) * scale,
        (area.bottom - area.top) * scale,
    );
    let grips = Grip::HANDLES.into_iter().filter(|grip| {
        let fits = |side, allowed, across: f32| match side {
            // На короткой стороне середина закрыла бы углы.
            Side::Middle => across >= ROOMY,
            Side::Start | Side::End => allowed,
        };
        !is_group && fits(grip.x, wide, size.0) && fits(grip.y, tall, size.1)
    });
    let position = |side, start: f32, end: f32| match side {
        Side::Start => start,
        Side::Middle => (start + end) / 2.0,
        Side::End => end,
    };
    rsx! {
        for grip in grips {
            div {
                key: "{grip:?}",
                class: "handle",
                "data-grip": format!("{:?}-{:?}", grip.x, grip.y),
                style: format!(
                    "left:{}px;top:{}px;cursor:{}",
                    position(grip.x, area.left, area.right) * scale,
                    position(grip.y, area.top, area.bottom) * scale,
                    cursor(grip),
                ),
                onpointerdown: {
                    let id = id.clone();
                    move |event: PointerEvent| grab(&event, Action::Resize { id: id.clone(), grip })
                },
            }
        }
    }
}

fn cursor(grip: Grip) -> &'static str {
    match (grip.x, grip.y) {
        (Side::Middle, _) => "ns-resize",
        (_, Side::Middle) => "ew-resize",
        (x, y) if x == y => "nwse-resize",
        _ => "nesw-resize",
    }
}

/// Продолжает начатое действие.
pub fn follow(event: &PointerEvent) {
    let editor = editor();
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
    editor.drag_to(point(event), keys);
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
            Action::Move { .. } => Some("move"),
            Action::Resize { grip, .. } | Action::Panel(grip) => Some(cursor(*grip)),
            Action::Marquee => Some("crosshair"),
        }
    });
    let Some(cursor) = cursor() else {
        return rsx! {};
    };
    rsx! {
        div { class: "shield", style: "cursor:{cursor}", Ghost {} }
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
    let Action::Create(new) = drag.action else {
        return rsx! {};
    };
    let (x, y) = drag.pointer;
    rsx! {
        div { class: "ghost", style: "left:{x}px;top:{y}px", {names::new(editor.panel(), new)} }
    }
}
