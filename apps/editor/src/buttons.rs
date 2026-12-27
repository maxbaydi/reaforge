//! Картинки вне панелей: тулбары, клипы, окно маршрутов, клавиши, вкладки.

use catalog::{Format, SCROLLBAR, Window, WindowImage, window_image, window_images};
use dioxus::prelude::*;
use preview::{Gallery, ScrollBar, Thumb};

use crate::editor::editor;
use crate::signs;
use crate::stage::Page;
use crate::swap::{Goal, enter, leave};
use crate::text::t;

/// Наибольший размер образца фона: в своём размере фон тулбара занял бы весь ряд.
const LARGEST: (f32, f32) = (96.0, 28.0);

/// Страница, на которой только эти картинки.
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

/// Картинки по окнам, кроме тех, что уже стоят на холсте.
#[component]
pub fn ButtonSections(#[props(default)] except: &'static [&'static str]) -> Element {
    rsx! {
        for window in Window::ALL {
            Section { key: "{window:?}", window, except }
        }
    }
}

/// Редкое свёрнуто, пока его не откроют или не найдут поиском.
fn is_rare(window: Window) -> bool {
    matches!(window, Window::Rare | Window::Info)
}

#[component]
fn Section(window: Window, except: &'static [&'static str]) -> Element {
    let editor = editor();
    let zoom = editor.stage.read().zoom();
    let is_here = use_memo(move || {
        let picture = editor.picture.read();
        let known = picture.as_deref().and_then(window_image);
        known.is_some_and(|known| known.window == window)
    });
    // Общая полоса прокрутки действует во всех окнах сразу.
    let common = (window == Window::Grounds).then_some(SCROLLBAR);
    let own = window_images().filter(|known| known.window == window);
    let names = common.into_iter().chain(own.map(|known| known.name));
    let names = names.filter(|name| !except.contains(name));
    let content = rsx! {
        div { class: "buttons", style: "zoom:{zoom};--zoom:{zoom}",
            for name in names {
                WindowButton { key: "{name}", name }
            }
        }
    };
    let title = signs::window(window);
    rsx! {
        section {
            if is_rare(window) {
                details { open: is_here(),
                    summary { {title} }
                    {content}
                }
            } else {
                h2 { {title} }
                {content}
            }
        }
    }
}

/// Картинка окна: щелчок открывает её вид.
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
    let is_tile = window_image(name).is_none_or(|known| known.format != Format::Button);
    let is_spare = !gallery.is_own(name);
    let label = signs::window_image(name);
    let title = match is_spare {
        true => {
            let own = t(
                "пока не поменяете, рисует сам REAPER",
                "drawn by REAPER itself until you change it",
            );
            format!("{label} — {own}")
        }
        false => label.clone(),
    };
    rsx! {
        button {
            class: if is_tile { "window-button tile" } else { "window-button" },
            "data-image": name,
            "data-spare": "{is_spare}",
            title,
            "aria-label": "{label}",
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
            {sample(name, gallery)}
            if is_tile {
                span { "{label}" }
            }
        }
    }
}

/// Образец картинки в размере, в котором её видно.
fn sample(name: &'static str, gallery: &Gallery) -> Element {
    let gallery = gallery.clone();
    match window_image(name) {
        None
        | Some(WindowImage {
            format: Format::Scrollbar,
            ..
        }) => rsx! {
            i { class: "bar",
                ScrollBar { image: name, gallery, vertical: false }
            }
        },
        Some(known) => {
            let is_ground = known.format == Format::Backdrop;
            let size = (known.width.min(LARGEST.0), known.height.min(LARGEST.1));
            rsx! {
                Thumb { image: name, gallery, size: is_ground.then_some(size) }
            }
        }
    }
}
