//! Левая колонка: панели, слои показанной панели и список того, что можно
//! добавить.

use catalog::Panel;
use dioxus::prelude::*;
use editing::New;

use crate::canvas::grab;
use crate::colors::Areas;
use crate::drag::Action;
use crate::editor::editor;
use crate::find::{Finder, Results};
use crate::layers::Layers;
use crate::names;
use crate::stage::Page;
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
        (
            Page::Buttons,
            t("Кнопки и фоны окон", "Window buttons and backgrounds"),
        ),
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

#[component]
fn Additions() -> Element {
    let editor = editor();
    let (panel, design) = (editor.panel(), editor.design());
    let known = editing::available(&design, panel).map(|known| New::Known(known.id));
    let known: Vec<New> = known.collect();
    rsx! {
        div { class: "additions",
            h2 { {t("Свои", "Custom")} }
            for new in [New::Text, New::Button, New::Fill, New::Picture] {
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
