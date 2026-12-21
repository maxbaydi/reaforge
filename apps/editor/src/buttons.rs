//! Кнопки вне панелей: тулбары, клипы, обозреватель, таблицы.

use catalog::{Window, window_images};
use dioxus::prelude::*;
use preview::Thumb;

use crate::editor::editor;
use crate::signs;
use crate::stage::Page;
use crate::swap::{Goal, enter, leave};

/// Страница, на которой только эти кнопки.
#[component]
pub fn Buttons() -> Element {
    let mut picture = editor().picture;
    rsx! {
        div {
            class: "desk windows",
            // Щелчок мимо кнопок снимает выбор.
            onclick: move |_| picture.set(None),
            ButtonSections {}
        }
    }
}

/// Кнопки по окнам, кроме тех, что уже стоят на холсте.
#[component]
pub fn ButtonSections(#[props(default)] except: &'static [&'static str]) -> Element {
    let zoom = editor().stage.read().zoom();
    rsx! {
        for window in Window::ALL {
            section { key: "{window:?}",
                h2 { {signs::window(window)} }
                div { class: "buttons", style: "zoom:{zoom}",
                    for known in window_images().filter(|known| known.window == window) {
                        if !except.contains(&known.name) {
                            WindowButton { key: "{known.name}", name: known.name }
                        }
                    }
                }
            }
        }
    }
}

/// Кнопка окна: щелчок открывает её вид.
#[component]
pub fn WindowButton(name: &'static str) -> Element {
    let editor = editor();
    let goal = move || Goal::Button(name.to_owned());
    let is_chosen = use_memo(move || {
        let is_open = editor.stage.read().page == Page::Buttons;
        is_open && editor.picture.read().as_deref() == Some(name)
    });
    let is_over = use_memo(move || *editor.over.read() == Some(goal()));
    let gallery = editor.gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    rsx! {
        button {
            class: "window-button",
            "data-image": name,
            title: signs::window_image(name),
            "aria-label": signs::window_image(name),
            "aria-pressed": "{is_chosen}",
            "data-over": "{is_over}",
            onpointerenter: move |_| {
                if editor.has_icon() {
                    enter(goal());
                }
            },
            onpointerleave: move |_| leave(&goal()),
            ondragover: move |_| enter(goal()),
            ondragleave: move |_| leave(&goal()),
            oncontextmenu: move |event| {
                editor.focus_button(name);
                editor.open_menu(&event, Some(goal()));
            },
            onclick: move |event| {
                event.stop_propagation();
                editor.focus_button(name);
            },
            Thumb { image: name, gallery: gallery.clone() }
        }
    }
}
