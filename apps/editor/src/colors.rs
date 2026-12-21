//! Цвета окон REAPER: список по областям и правка каждого.

use dioxus::prelude::*;
use project::{Area, ColorKey, Paint, Project, color_key, color_keys};

use crate::editor::editor;
use crate::fields::{Choice, Source};
use crate::icon::{self, IconButton};
use crate::input::Input;
use crate::more::More;
use crate::paint::PaintField;
use crate::signs;
use crate::skins::{ItemPresets, ItemShape};
use crate::text::t;

/// Название цвета на языке окна.
pub fn key_name(key: &'static ColorKey) -> &'static str {
    let names = key.names.as_ref();
    names.map_or(key.key.as_str(), |(russian, english)| {
        t(russian.as_str(), english.as_str())
    })
}

/// Цвет, который действует: свой или выведенный из палитры.
pub fn key_paint(project: &Project, key: &str) -> Option<Paint> {
    let own = project.colors.get(key).copied();
    let known = || project.window_color(color_key(key)?).map(Paint::solid);
    own.or_else(known)
}

/// Правка цвета, которая продолжается, пока поле не потеряло фокус.
pub fn paint_key(key: &'static str, paint: Paint) {
    editor().continue_theme(&format!("color {key}"), |project| {
        project.colors.insert(key.to_owned(), paint);
    });
}

/// Возвращает цвет палитры.
pub fn reset_key(key: &'static str) {
    editor().change(|project| {
        project.colors.remove(key);
    });
}

/// Области цветов в левой колонке.
#[component]
pub fn Areas() -> Element {
    let mut search = editor().search;
    let shown = search.read().area;
    rsx! {
        nav { class: "panels areas", "aria-label": t("Области", "Areas"),
            for area in Area::ALL {
                button {
                    key: "{area:?}",
                    "aria-current": if area == shown { "true" },
                    onclick: move |_| {
                        let mut search = search.write();
                        search.area = area;
                        search.text.clear();
                        search.key = None;
                    },
                    {signs::area(area)}
                }
            }
        }
    }
}

/// Цвета, которые у клипа на виду, и как они здесь называются.
const CLIP_COLORS: [(&str, (&str, &str)); 3] = [
    ("col_mi_bg", ("Цвет клипа", "Clip color")),
    ("col_tr1_itembgsel", ("Цвет выделенного", "Selected color")),
    ("col_tr1_peaks", ("Волна", "Waveform")),
];
/// Сколько первых цветов других областей на виду.
const MAIN_COLORS: usize = 6;

/// Цвета выбранной области или найденные по названию.
#[component]
pub fn ColorList() -> Element {
    let editor = editor();
    let mut search = editor.search;
    let current = search.read().clone();
    let text = current.text.trim().to_lowercase();
    let has_key = |key: &ColorKey| current.key == Some(key.key.as_str());
    let is_clip = text.is_empty() && current.area == Area::Items;
    let is_shown = |key: &&ColorKey| {
        let Some((russian, english)) = &key.names else {
            return false;
        };
        let mut names = [russian, english, &key.key].into_iter();
        match text.is_empty() {
            true => key.area == current.area,
            false => names.any(|name| name.to_lowercase().contains(&text)),
        }
    };
    let on_clip =
        |key: &ColorKey| is_clip && CLIP_COLORS.iter().any(|(known, _)| *known == key.key);
    let shown = color_keys().iter().filter(is_shown);
    let mut keys: Vec<&'static ColorKey> = shown.filter(|key| !on_clip(key)).collect();
    // Выбранный на образце цвет — первым, чтобы его не искать.
    keys.sort_by_key(|key| !has_key(key));
    let chosen = keys.first().is_some_and(|key| has_key(key));
    let main = match (text.is_empty(), is_clip) {
        (false, _) => keys.len(),
        (true, true) => usize::from(chosen),
        (true, false) => MAIN_COLORS.min(keys.len()),
    };
    let rest = keys.split_off(main);
    let name = t("Найти цвет", "Find a color");
    let field = |key: &'static ColorKey| {
        rsx! {
            KeyField { key: "{key.key}", of: key.key.as_str(), chosen: has_key(key) }
        }
    };
    rsx! {
        if is_clip {
            h1 { class: "subject", {t("Клип", "Clip")} }
            ItemPresets {}
            for (key , (russian , english)) in CLIP_COLORS {
                KeyField {
                    key: "{key}",
                    of: key,
                    title: t(russian, english),
                    chosen: current.key == Some(key),
                }
            }
            ItemShape { is_main: true }
            p { class: "hint",
                {t(
                    "Если у трека свой цвет, REAPER красит клип в него.",
                    "A track with a color of its own paints its clips with it.",
                )}
            }
        } else if text.is_empty() {
            h1 { class: "subject", {signs::area(current.area)} }
        }
        for key in keys.iter().copied() {
            {field(key)}
        }
        if keys.is_empty() && !text.is_empty() {
            p { class: "hint", {t("Такого цвета нет.", "There is no such color.")} }
        }
        More {
            if is_clip {
                ItemShape { is_main: false }
                NamePlace {}
            }
            section {
                Input {
                    name,
                    placeholder: name,
                    value: current.text.clone(),
                    oninput: move |text| search.write().text = text,
                }
            }
            for key in rest.iter().copied() {
                {field(key)}
            }
        }
    }
}

/// Где на холсте стоит название клипа. В тему это не входит: место выбирают в
/// настройках REAPER.
#[component]
fn NamePlace() -> Element {
    let mut stage = editor().stage;
    let current = stage.read();
    if !current.whole {
        return rsx! {};
    }
    let places = [
        (false, t("Над клипом", "Above the clip")),
        (true, t("Внутри", "Inside")),
    ];
    rsx! {
        div { class: "field",
            span { {t("Название на холсте", "Name on the canvas")} }
            div { class: "choices",
                for (is_inside , name) in places {
                    Choice {
                        key: "{name}",
                        name,
                        chosen: current.names_inside == is_inside,
                        onclick: move |_| stage.write().names_inside = is_inside,
                    }
                }
            }
        }
        p { class: "hint",
            {t(
                "Место названия и отступ от края задаёт сам REAPER. Над клипом или внутри — переключает его действие «Toggle displaying labels above/within media items».",
                "REAPER itself sets the place of the name and its margin. Its action “Toggle displaying labels above/within media items” moves it.",
            )}
        }
    }
}

#[component]
pub fn KeyField(
    of: &'static str,
    /// Название вместо обычного.
    title: Option<&'static str>,
    #[props(default)] chosen: bool,
) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    let is_own = project.colors.contains_key(of);
    let name = title.or_else(|| color_key(of).map(key_name)).unwrap_or(of);
    rsx! {
        div { class: "property", "data-color": of, "data-chosen": "{chosen}",
            PaintField {
                name,
                opaque: true,
                value: key_paint(project, of),
                source: if is_own { Source::Own } else { Source::Inherited },
                onchange: move |paint| paint_key(of, paint),
            }
            if is_own {
                IconButton {
                    name: t("Вернуть цвет палитры", "Back to the palette color"),
                    drawing: icon::RESET,
                    onclick: move |()| reset_key(of),
                }
            }
        }
    }
}
