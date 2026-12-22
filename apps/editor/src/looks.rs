//! Виды темы, которыми можно нарисовать выбранное: образцы вместо списка имён.

use catalog::Format;
use dioxus::prelude::*;
use project::{Project, Skin, suits};

use crate::editor::editor;
use crate::skins::Sample;
use crate::text::t;

fn looks(project: &Project, format: Format) -> Vec<Skin> {
    let skins = project.art.skins.iter();
    let fitting = skins.filter(|skin| suits(&skin.shape, format));
    fitting.cloned().collect()
}

/// Есть ли из чего выбирать. Фон бывает и без вида, остальным нужен второй вид.
pub fn has_choice(project: &Project, format: Format) -> bool {
    let bare = usize::from(format == Format::Backdrop);
    looks(project, format).len() + bare > 1
}

/// Образцы видов темы: щелчок рисует выбранное этим видом.
#[component]
pub fn ThemeLooks(format: Format, images: Vec<String>) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    if !has_choice(project, format) {
        return rsx! {};
    }
    let worn = |image: &String| {
        let skin = editing::skin_for(project, image, format);
        skin.map(|skin| skin.id.clone())
    };
    let mut all = images.iter().map(worn);
    let first = all.next();
    // `None` — картинки нарисованы разными видами.
    let current = first.filter(|first| all.all(|next| next == *first));
    let wear = |id: Option<String>| {
        let images = images.clone();
        move |()| {
            editor.change(|project| editing::wear_skin(project, &images, format, id.as_deref()));
        }
    };
    let take_off = wear(None);
    rsx! {
        div { class: "samples looks",
            if format == Format::Backdrop {
                button {
                    class: "sample bare",
                    "aria-pressed": "{current == Some(None)}",
                    onclick: move |_| take_off(()),
                    span { {t("Без вида", "No look")} }
                }
            }
            for skin in looks(project, format) {
                Sample {
                    key: "{skin.id}",
                    name: skin.id.clone(),
                    shape: skin.shape.clone(),
                    chosen: current.as_ref() == Some(&Some(skin.id.clone())),
                    titled: true,
                    onclick: wear(Some(skin.id)),
                }
            }
        }
    }
}
