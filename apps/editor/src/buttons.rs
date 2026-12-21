//! Страница кнопок вне панелей: тулбары, клипы, обозреватель, таблицы.

use catalog::{Window, window_images};
use dioxus::prelude::*;
use preview::Thumb;

use crate::editor::{Tab, editor};
use crate::signs;

#[component]
pub fn Buttons() -> Element {
    let mut editor = editor();
    let gallery = editor.gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    let zoom = editor.stage.read().zoom;
    let mut picture = editor.picture;
    rsx! {
        div {
            class: "desk windows",
            // Щелчок мимо кнопок снимает выбор.
            onclick: move |_| picture.set(None),
            for window in Window::ALL {
                section { key: "{window:?}",
                    h2 { {signs::window(window)} }
                    div { class: "buttons", style: "zoom:{zoom}",
                        for known in window_images().filter(|known| known.window == window) {
                            button {
                                key: "{known.name}",
                                "data-image": known.name,
                                title: signs::window_image(known.name),
                                "aria-label": signs::window_image(known.name),
                                "aria-pressed": "{picture.read().as_deref() == Some(known.name)}",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    picture.set(Some(known.name.to_owned()));
                                    editor.tab.set(Tab::Look);
                                },
                                Thumb { image: known.name, gallery: gallery.clone() }
                            }
                        }
                    }
                }
            }
        }
    }
}
