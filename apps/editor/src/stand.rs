//! Панель на холсте: сама панель, рамка выделения, маркеры и направляющие.

use std::rc::Rc;

use catalog::Panel;
use dioxus::prelude::*;
use editing::{Edge, Grip, Side};
use preview::PanelView;
use walter::Area;

use crate::canvas::{adds, grab, is_primary, point};
use crate::drag::Action;
use crate::editor::editor;
use crate::reaper;
use crate::scene::arrange;
use crate::swap::Goals;
use crate::text::t;

/// Сторона, на которой хватает места маркеру посередине, в точках экрана.
const ROOMY: f32 = 32.0;

/// Панель темы, которую можно менять прямо на холсте. На общем холсте их много,
/// а выделение и маркеры видны на той, что открыта.
#[component]
pub fn Stand(panel: Panel, #[props(default)] example: usize) -> Element {
    let mut editor = editor();
    let mut mounted: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_open = use_memo(move || editor.stage.read().is_open(panel, example));
    use_effect(move || {
        if is_open() {
            editor.frame.set(mounted());
        }
    });
    let shown = use_memo(move || {
        let stage = editor.stage.read();
        arrange(&stage, &editor.boards.read(), panel, example)
    });
    let stage = use_memo(move || {
        let stage = editor.stage.read();
        let has_width = stage.limits().width.is_some() && !stage.is_fluid();
        (
            stage.scale,
            stage.zoom(),
            stage.who(panel, example),
            has_width,
        )
    });
    let gallery = editor.gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    let (scale, zoom, who, has_width) = stage();
    let shown = shown.read();
    let (state, pieces) = &*shown;
    // Списки, которые в REAPER выключены его настройками, полоса не показывает.
    let hidden = reaper::hidden_lists(editor.document.read().project());
    let mut drawn = pieces.clone();
    for piece in &mut drawn {
        piece.lists.retain(|list| !hidden.contains(&list.id));
    }
    let size = f32::from(zoom) * scale.factor();
    // Нажатие сначала открывает панель, а потом работает как обычно.
    let mut open = move || {
        editor.focus(panel, example);
        editor.frame.set(mounted.peek().clone());
    };
    rsx! {
        div {
            class: "board",
            "data-panel": "{panel:?}",
            "data-open": "{is_open}",
            style: "width:{state.width * size}px;height:{state.height * size}px",
            onmounted: move |event| mounted.set(Some(event.data())),
            onpointerdown: move |event| {
                if is_primary(&event) {
                    event.stop_propagation();
                    open();
                    editor.press(point(&*event.data()), adds(&event));
                }
            },
            // Щелчок по панели — не щелчок по цвету окна под ней.
            onclick: move |event| event.stop_propagation(),
            oncontextmenu: move |event| {
                event.stop_propagation();
                open();
                editor.open_menu_at(&event);
            },
            div { class: "zoomed", style: "zoom:{zoom}",
                PanelView {
                    panel,
                    scale,
                    width: state.width,
                    height: state.height,
                    pieces: drawn,
                    fonts: editor.fonts.read().clone(),
                    gallery: gallery.clone(),
                    flags: state.flags.clone(),
                    who,
                }
            }
            if is_open() {
                Marks { scale: size }
            }
            Goals { panel, pieces: pieces.clone(), size: (state.width, state.height), scale }
            if is_open() {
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
        }
    }
}

pub fn place(area: Area, scale: f32) -> String {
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

/// Вид указателя над маркером.
pub fn cursor(grip: Grip) -> &'static str {
    match (grip.x, grip.y) {
        (Side::Middle, _) => "ns-resize",
        (_, Side::Middle) => "ew-resize",
        (x, y) if x == y => "nwse-resize",
        _ => "nesw-resize",
    }
}
