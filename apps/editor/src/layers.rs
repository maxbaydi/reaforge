//! Список слоёв: что лежит на панели и в каком порядке. Строку можно перетащить
//! на другое место, в другой ряд или вынести из ряда.

use catalog::Panel;
use dioxus::prelude::*;
use project::Design;

use crate::canvas::grab;
use crate::drag::{Action, Drag, ancestors};
use crate::editor::editor;
use crate::names;
use crate::swap::Goal;
use crate::text::t;

/// Строка списка слоёв.
struct Row {
    id: String,
    depth: usize,
    is_group: bool,
}

/// Элементы сверху вниз; группа стоит там, где лежит её верхний элемент.
fn rows(design: &Design) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut roots: Vec<String> = Vec::new();
    for element in &design.elements {
        let root = ancestors(design, &element.id).last();
        let root = root.unwrap_or(&element.id).to_owned();
        if !roots.contains(&root) {
            branch(design, &root, 0, &mut rows);
            roots.push(root);
        }
    }
    rows
}

fn branch(design: &Design, id: &str, depth: usize, rows: &mut Vec<Row>) {
    let group = design.groups.iter().find(|group| group.id == id);
    rows.push(Row {
        id: id.to_owned(),
        depth,
        is_group: group.is_some(),
    });
    // Глубже, чем групп на панели, вложенности быть не может.
    for item in group.into_iter().flat_map(|group| &group.items) {
        if depth <= design.groups.len() {
            branch(design, item, depth + 1, rows);
        }
    }
}

#[component]
pub fn Layers() -> Element {
    let editor = editor();
    // Пока строку несут, остальные показывают, куда она ляжет.
    let carried = use_memo(move || carried(editor.drag.read().as_ref()));
    let (panel, design) = (editor.panel(), editor.design());
    let areas = editor.areas.read();
    let selection = editor.selection.read();
    let rows = rows(&design);
    if rows.is_empty() {
        return rsx! {
            p { class: "hint",
                {t(
                    "Панель пустая. Откройте «Добавить» и перетащите элементы на холст.",
                    "The panel is empty. Open “Add” and drag elements onto the canvas.",
                )}
            }
        };
    }
    rsx! {
        ul { class: "layers", "aria-label": t("Слои", "Layers"),
            for row in rows {
                li {
                    key: "{row.id}",
                    class: if row.is_group { "group" },
                    style: "--depth:{row.depth}",
                    button {
                        class: "name",
                        "data-layer": "{row.id}",
                        "aria-pressed": "{selection.contains(&row.id)}",
                        oncontextmenu: {
                            let id = row.id.clone();
                            move |event| {
                                if !editor.selection.peek().contains(&id) {
                                    editor.select(vec![id.clone()]);
                                }
                                editor.open_menu(&event, Some(Goal::Element(panel, id.clone())));
                            }
                        },
                        onpointerdown: {
                            let id = row.id.clone();
                            move |event| grab(&event, Action::Layer(carry(&id)))
                        },
                        onclick: {
                            let id = row.id.clone();
                            move |event: MouseEvent| pick(&id, event.modifiers().shift() || event.modifiers().ctrl())
                        },
                        {names::item(&design, panel, &row.id)}
                    }
                    if has_place(&design, panel, &row.id) {
                        Eye { id: row.id.clone(), shown: areas.get(&row.id).is_some() }
                    }
                    for (at , spot) in spots(&design, &row, &carried.read()).into_iter().enumerate() {
                        Landing { key: "{at}", spot }
                    }
                }
            }
        }
    }
}

/// Место между строками, куда можно положить слой.
#[derive(Clone, Debug, PartialEq)]
struct Spot {
    /// Группа и место в ней среди остальных её элементов.
    home: (String, usize),
    /// Над строкой или под ней.
    side: &'static str,
    /// Глубина будущей строки.
    depth: usize,
    /// Место занимает только отступ строки: рядом с ним есть место глубже.
    is_indent: bool,
}

/// Строки, которые несут: нажатая или все выделенные, если она среди них.
fn carry(id: &str) -> Vec<String> {
    let editor = editor();
    let design = editor.design();
    let selected = editor.selection.peek();
    if !selected.iter().any(|known| known == id) {
        return vec![id.to_owned()];
    }
    // Порядок — как в списке, а не как их выделяли.
    let rows = rows(&design).into_iter().map(|row| row.id);
    rows.filter(|id| selected.contains(id)).collect()
}

fn carried(drag: Option<&Drag>) -> Vec<String> {
    match drag {
        Some(Drag {
            action: Action::Layer(ids),
            moved: true,
            ..
        }) => ids.clone(),
        _ => Vec::new(),
    }
}

/// Имя ряда, которым в месте вставки названа сама панель.
pub const PANEL: &str = "";

/// Куда можно положить слои у этой строки. Последние места перекрывают первые.
fn spots(design: &Design, row: &Row, carried: &[String]) -> Vec<Spot> {
    let is_carried = |id: &str| carried.iter().any(|known| known == id);
    if carried.is_empty() || is_carried(&row.id) || ancestors(design, &row.id).any(is_carried) {
        return Vec::new();
    }
    // Группа, место строки среди остающихся и последняя ли она там.
    let place = |id: &str| {
        let group = editing::parent(design, id)?;
        let mut others = group.items.iter().filter(|item| !is_carried(item));
        let at = others.position(|item| item == id)?;
        Some((group.id.clone(), at, others.next().is_none()))
    };
    // Рядом со строкой самой панели слой выходит из своего ряда на панель.
    let panel = |side, is_indent| Spot {
        home: (PANEL.to_owned(), 0),
        side,
        depth: 0,
        is_indent,
    };
    let mut spots = Vec::new();
    let own = place(&row.id);
    match &own {
        Some((group, at, _)) => spots.push(Spot {
            home: (group.clone(), *at),
            side: "above",
            depth: row.depth,
            is_indent: false,
        }),
        None => spots.push(panel("above", false)),
    }
    if row.is_group {
        spots.push(Spot {
            home: (row.id.clone(), 0),
            side: "below",
            depth: row.depth + 1,
            is_indent: false,
        });
        return spots;
    }
    if own.is_none() {
        spots.push(panel("below", false));
        return spots;
    }
    // Под последней строкой группы можно лечь и в неё, и рядом с ней, а под
    // последней строкой ряда панели — и на саму панель.
    let mut next = own;
    let mut depth = row.depth;
    while let Some((group, at, is_last)) = next {
        next = if is_last { place(&group) } else { None };
        spots.push(Spot {
            home: (group, at + 1),
            side: "below",
            depth,
            is_indent: depth < row.depth,
        });
        depth = depth.saturating_sub(1);
        // Ряд самой панели кончился: левее него — только панель.
        if is_last && next.is_none() {
            spots.push(panel("below", true));
        }
    }
    spots
}

#[component]
fn Landing(spot: Spot) -> Element {
    let mut drag = editor().drag;
    let Spot {
        home,
        side,
        depth,
        is_indent,
    } = spot;
    let mut is_here = use_signal(|| false);
    let mut aim = move |home: Option<(String, usize)>| {
        is_here.set(home.is_some());
        if let Some(drag) = drag.write().as_mut() {
            drag.home = home;
        }
    };
    rsx! {
        div {
            class: "gap {side}",
            class: if is_indent { "indent" },
            style: "--depth:{depth}",
            onpointerenter: move |_| aim(Some(home.clone())),
            onpointerleave: move |_| aim(None),
        }
        if is_here() {
            div { class: "landing {side}", style: "--depth:{depth}" }
        }
    }
}

/// У списков микшера своего места нет, поэтому и скрыть их нельзя.
fn has_place(design: &Design, panel: Panel, id: &str) -> bool {
    let is_group = design.groups.iter().any(|group| group.id == id);
    is_group || catalog::kind(panel, id).is_some_and(|kind| kind.is_placed())
}

fn pick(id: &str, adds: bool) {
    let editor = editor();
    let mut ids = editor.selection.peek().clone();
    let known = ids.iter().position(|known| known == id);
    match (adds, known) {
        (true, Some(at)) => drop(ids.remove(at)),
        (true, None) => ids.push(id.to_owned()),
        (false, _) => ids = vec![id.to_owned()],
    }
    editor.select(ids);
}

#[component]
fn Eye(id: String, shown: bool) -> Element {
    let editor = editor();
    let name = match shown {
        true => t("Скрыть", "Hide"),
        false => t("Показать", "Show"),
    };
    rsx! {
        button {
            class: "eye",
            title: name,
            "aria-label": name,
            "aria-pressed": "{shown}",
            onclick: move |_| editor.set_visible(std::slice::from_ref(&id), !shown),
        }
    }
}
