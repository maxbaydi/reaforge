//! Действия над выделенным: выравнивание, слои, группы, копия, удаление.

use dioxus::prelude::*;
use editing::{Edge, Layer};
use project::Flow;

use crate::editor::editor;
use crate::icon::{self, IconButton};
use crate::text::t;

#[component]
pub fn Tools(ids: Vec<String>) -> Element {
    let editor = editor();
    let design = editor.design();
    let has = |id: &String| design.elements.iter().any(|element| element.id == *id);
    let single = match ids.as_slice() {
        [id] => Some(id.clone()),
        _ => None,
    };
    let is_group = design.groups.iter().any(|group| ids.contains(&group.id));
    let is_own = ids.iter().any(|id| id.starts_with(catalog::CUSTOM_PREFIX));
    let is_free = ids.iter().any(|id| editing::parent(&design, id).is_none());
    let aligned = move |edge| {
        let (ids, areas) = (editor.selection.peek().clone(), editor.areas.peek().clone());
        let view = editor.view.peek().clone();
        editor.change_design(|design| editing::align(design, &ids, &areas, &view, edge));
    };
    let spread = move |flow| {
        let (ids, areas) = (editor.selection.peek().clone(), editor.areas.peek().clone());
        let view = editor.view.peek().clone();
        editor.change_design(|design| editing::distribute(design, &ids, &areas, &view, flow));
    };
    let edges = [
        (
            Edge::Left,
            icon::ALIGN_EDGE,
            0,
            t("По левому краю", "Align left"),
        ),
        (
            Edge::CenterX,
            icon::ALIGN_CENTER,
            0,
            t("По центру по горизонтали", "Align horizontal centers"),
        ),
        (
            Edge::Right,
            icon::ALIGN_EDGE,
            180,
            t("По правому краю", "Align right"),
        ),
        (
            Edge::Top,
            icon::ALIGN_EDGE,
            90,
            t("По верхнему краю", "Align top"),
        ),
        (
            Edge::CenterY,
            icon::ALIGN_CENTER,
            90,
            t("По центру по вертикали", "Align vertical centers"),
        ),
        (
            Edge::Bottom,
            icon::ALIGN_EDGE,
            270,
            t("По нижнему краю", "Align bottom"),
        ),
    ];
    let layers = [
        (
            Layer::Top,
            icon::RAISE_TOP,
            0,
            t("На самый верх", "Bring to front"),
        ),
        (Layer::Up, icon::RAISE, 0, t("Слоем выше", "Bring forward")),
        (
            Layer::Down,
            icon::RAISE,
            180,
            t("Слоем ниже", "Send backward"),
        ),
        (
            Layer::Bottom,
            icon::RAISE_TOP,
            180,
            t("В самый низ", "Send to back"),
        ),
    ];
    let layered = single.filter(has);
    rsx! {
        div { class: "tools", role: "toolbar", "aria-label": t("Действия", "Actions"),
            // Элементы группы расставляет она сама.
            if is_free {
                for (edge , drawing , turn , name) in edges {
                    IconButton {
                        key: "{name}",
                        name,
                        drawing,
                        turn,
                        onclick: move |()| aligned(edge),
                    }
                }
            }
            if ids.len() > 2 {
                IconButton {
                    name: t("Равные промежутки по горизонтали", "Distribute horizontally"),
                    drawing: icon::DISTRIBUTE,
                    onclick: move |()| spread(Flow::Row),
                }
                IconButton {
                    name: t("Равные промежутки по вертикали", "Distribute vertically"),
                    drawing: icon::DISTRIBUTE,
                    turn: 90,
                    onclick: move |()| spread(Flow::Column),
                }
            }
            if ids.len() > 1 {
                IconButton {
                    name: t("Собрать в ряд", "Group into a row"),
                    drawing: icon::ROW,
                    onclick: move |()| editor.group_selected(Some(Flow::Row)),
                }
                IconButton {
                    name: t("Собрать в колонку", "Group into a column"),
                    drawing: icon::ROW,
                    turn: 90,
                    onclick: move |()| editor.group_selected(Some(Flow::Column)),
                }
            }
            if is_group {
                IconButton {
                    name: t("Разобрать группу", "Ungroup"),
                    drawing: icon::UNGROUP,
                    onclick: move |()| editor.ungroup_selected(),
                }
            }
            if let Some(id) = layered {
                for (layer , drawing , turn , name) in layers {
                    IconButton {
                        key: "{name}",
                        name,
                        drawing,
                        turn,
                        onclick: {
                            let id = id.clone();
                            move |()| editor.change_design(|design| editing::raise(design, &id, layer))
                        },
                    }
                }
            }
            if is_own {
                IconButton {
                    name: t("Сделать копию", "Duplicate"),
                    drawing: icon::COPY,
                    onclick: move |()| editor.duplicate_selected(),
                }
            }
            IconButton {
                name: t("Удалить", "Delete"),
                drawing: icon::REMOVE,
                onclick: move |()| editor.remove_selected(),
            }
        }
    }
}
