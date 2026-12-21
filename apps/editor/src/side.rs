//! Левая колонка: панели, слои показанной панели и список того, что можно
//! добавить.

use catalog::Panel;
use dioxus::prelude::*;
use editing::New;
use project::Design;

use crate::canvas::grab;
use crate::colors::Areas;
use crate::drag::{Action, ancestors};
use crate::editor::editor;
use crate::find::{Finder, Results};
use crate::names;
use crate::stage::Page;
use crate::swap::Goal;
use crate::text::t;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Layers,
    Add,
}

#[component]
pub fn Side() -> Element {
    let sought = use_signal(String::new);
    rsx! {
        div { class: "side",
            Finder { text: sought }
            if sought.read().trim().is_empty() {
                Navigation {}
            } else {
                Results { text: sought }
            }
        }
    }
}

/// Панели, страницы и то, что лежит на открытой.
#[component]
fn Navigation() -> Element {
    let editor = editor();
    let mut tab = use_signal(|| Tab::Layers);
    let (whole, page, shown) = {
        let stage = editor.stage.read();
        (stage.whole, stage.page, stage.panel)
    };
    let pages = [
        (Page::Buttons, t("Тулбар и кнопки", "Toolbar and buttons")),
        (
            Page::Colors,
            t("Клипы и цвета окон", "Clips and window colors"),
        ),
    ];
    let tabs = [
        (Tab::Layers, t("Слои", "Layers")),
        (Tab::Add, t("Добавить", "Add")),
    ];
    rsx! {
        nav { class: "panels", "aria-label": t("Панели", "Panels"),
            button {
                "aria-current": if whole { "page" },
                onclick: move |_| editor.show_whole(),
                {t("Всё окно", "Whole window")}
            }
            for panel in Panel::ALL {
                button {
                    key: "{panel:?}",
                    "aria-current": if !whole && page == Page::Panel && panel == shown { "page" },
                    onclick: move |_| editor.show(panel),
                    {names::panel(panel)}
                }
            }
            for (known , name) in pages {
                button {
                    key: "{name}",
                    "aria-current": if !whole && known == page { "page" },
                    onclick: move |_| editor.show_page(known),
                    {name}
                }
            }
        }
        if page == Page::Colors {
            Areas {}
        }
        if page == Page::Panel {
            // На общем холсте список панелей не говорит, чьи это слои.
            if whole {
                h2 { class: "whose", {names::panel(shown)} }
            }
            div { class: "tabs", role: "tablist",
                for (known , name) in tabs {
                    button {
                        key: "{name}",
                        role: "tab",
                        "aria-selected": "{tab() == known}",
                        onclick: move |_| tab.set(known),
                        {name}
                    }
                }
            }
            match tab() {
                Tab::Layers => rsx! {
                    Layers {}
                },
                Tab::Add => rsx! {
                    Additions {}
                },
            }
        }
    }
}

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
fn Layers() -> Element {
    let editor = editor();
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
                        onclick: {
                            let id = row.id.clone();
                            move |event: MouseEvent| pick(&id, event.modifiers().shift() || event.modifiers().ctrl())
                        },
                        {names::item(&design, panel, &row.id)}
                    }
                    if has_place(&design, panel, &row.id) {
                        Eye { id: row.id.clone(), shown: areas.get(&row.id).is_some() }
                    }
                }
            }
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

#[component]
fn Additions() -> Element {
    let editor = editor();
    let (panel, design) = (editor.panel(), editor.design());
    let known = editing::available(&design, panel).map(|known| New::Known(known.id));
    let known: Vec<New> = known.collect();
    rsx! {
        div { class: "additions",
            h2 { {t("Свои", "Custom")} }
            for new in [New::Text, New::Button, New::Fill] {
                Addition { key: "{new:?}", panel, new }
            }
            if !known.is_empty() {
                h2 { {t("Элементы REAPER", "REAPER elements")} }
            }
            for new in known {
                Addition { key: "{new:?}", panel, new }
            }
            p { class: "hint",
                {t(
                    "Перетащите на холст или нажмите.",
                    "Drag onto the canvas or click.",
                )}
            }
        }
    }
}

#[component]
fn Addition(panel: Panel, new: New) -> Element {
    let editor = editor();
    rsx! {
        button {
            class: "addition",
            onpointerdown: move |event| grab(&event, Action::Create(new)),
            // Без перетаскивания элемент встаёт в середину панели.
            onclick: move |_| editor.create(new, None, None),
            {names::new(panel, new)}
        }
    }
}
