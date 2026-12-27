//! Место окна REAPER на холсте: цвет, а если тема его задаёт — рисунок.

use dioxus::prelude::*;
use preview::Cover;
use project::{Project, color_key};
use theme_io::Color;

use crate::colors::key_name;
use crate::editor::editor;
use crate::signs;
use crate::stage::Page;
use crate::swap::{Goal, enter, leave};

/// Цвет ключа для стилей окна.
fn css(project: &Project, key: &str) -> String {
    let color = color_key(key).and_then(|key| project.window_color(key));
    color.map_or_else(String::new, |color| color.to_string())
}

/// Действующий цвет окна строкой для стилей.
pub fn use_css(of: &'static str) -> Memo<String> {
    let document = editor().document;
    use_memo(use_reactive!(|(of,)| css(document.read().project(), of)))
}

/// Кусок окна: щелчок открывает его цвет, правая кнопка — быструю правку.
#[component]
pub fn Spot(
    /// Ключ цвета.
    of: &'static str,
    class: String,
    /// Цветом красится текст, а не фон.
    #[props(default)]
    ink: bool,
    /// Место на холсте, если его не задаёт класс.
    #[props(default)]
    place: String,
    /// Цвет трека, который закрывает цвет темы.
    tint: Option<Color>,
    /// Целое, меню которого открывает правая кнопка.
    whole: Option<&'static str>,
    /// Картинка, которой тема может закрыть это место. Пока её нет, место
    /// красится цветом.
    picture: Option<&'static str>,
    children: Element,
) -> Element {
    let editor = editor();
    let color = use_css(of);
    let own = use_memo(use_reactive!(
        |(picture,)| picture.filter(|image| editor.is_own(image))
    ));
    let chosen = use_memo(use_reactive!(|(of, picture)| {
        match editor.stage.read().page {
            Page::Colors => {
                let search = editor.search.read();
                search.key == Some(of) && search.picture == picture
            }
            Page::Buttons => own().is_some() && editor.picture.read().as_deref() == own(),
            Page::Panel => false,
        }
    }));
    let goal = move || picture.map(|image| Goal::Button(image.to_owned()));
    let color = tint.map_or_else(&*color, |tint| tint.to_string());
    let paint = if ink { "color" } else { "background" };
    rsx! {
        div {
            class: "spot {class}",
            class: if own().is_some() { "drawn" },
            "data-key": of,
            "data-chosen": "{chosen}",
            title: match own() {
                Some(image) => Some(signs::window_image(image)),
                None => color_key(of).map(|key| key_name(key).to_owned()),
            },
            style: "{paint}:{color};{place}",
            onclick: move |event| {
                event.stop_propagation();
                editor.focus_place(of, picture);
            },
            oncontextmenu: move |event| {
                editor.focus_place(whole.unwrap_or(of), picture);
                editor.open_menu(&event, goal().filter(|_| own().is_some()));
            },
            // Брошенный сюда файл становится рисунком этого места.
            ondragover: move |_| {
                if let Some(goal) = goal() {
                    enter(goal);
                }
            },
            ondragleave: move |_| {
                if let Some(goal) = goal() {
                    leave(&goal);
                }
            },
            if let Some(image) = own() {
                Drawn { image }
            }
            {children}
        }
    }
}

/// Картинка темы во всё место: её края не тянутся, как и в REAPER.
#[component]
fn Drawn(image: &'static str) -> Element {
    let gallery = editor().gallery;
    let gallery = gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    rsx! {
        Cover { image, gallery: gallery.clone() }
    }
}
