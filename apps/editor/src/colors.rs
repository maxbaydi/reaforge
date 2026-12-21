//! Цвета окон REAPER: образец главного окна и список цветов по областям.

use dioxus::prelude::*;
use project::{Area, ColorKey, Paint, Project, color_key, color_keys};

use crate::editor::{Tab, editor};
use crate::fields::{PaintField, Source};
use crate::icon::{self, IconButton};
use crate::signs;
use crate::text::t;

/// Цвет ключа для стилей окна.
fn css(project: &Project, key: &str) -> String {
    let color = color_key(key).and_then(|key| project.window_color(key));
    color.map_or_else(String::new, |color| color.to_string())
}

/// Кусок образца: щелчок показывает его цвет в списке.
#[component]
fn Spot(
    /// Ключ цвета.
    of: &'static str,
    class: String,
    /// Цветом красится текст, а не фон.
    #[props(default)]
    ink: bool,
    children: Element,
) -> Element {
    let mut editor = editor();
    let document = editor.document.read();
    let color = css(document.project(), of);
    let paint = if ink { "color" } else { "background" };
    let known = color_key(of);
    let title = known.and_then(|key| key.names.as_ref());
    let title = title.map(|(russian, english)| t(russian.as_str(), english.as_str()));
    let chosen = editor.search.read().key == Some(of);
    rsx! {
        div {
            class: "spot {class}",
            "data-key": of,
            "data-chosen": "{chosen}",
            title,
            style: "{paint}:{color}",
            onclick: move |event| {
                event.stop_propagation();
                let mut search = editor.search.write();
                search.text.clear();
                search.key = Some(of);
                if let Some(known) = known {
                    search.area = known.area;
                }
                drop(search);
                editor.tab.set(Tab::Properties);
            },
            {children}
        }
    }
}

/// Волна клипа: одна и та же, чтобы образец не мелькал.
const WAVE: &str = "M0 20 4 12 8 24 12 6 16 30 20 10 24 26 28 14 32 22 36 4 40 32 44 9 48 27 52 16 56 24 60 11 64 29 68 8 72 25 76 15 80 21 84 7 88 31 92 13 96 23 100 20";

#[component]
fn Clip(
    back: &'static str,
    label: &'static str,
    wave: &'static str,
    place: &'static str,
) -> Element {
    rsx! {
        Spot { of: back, class: "clip {place}",
            Spot { of: label, class: "clip-name", ink: true, "Vocals 01" }
            Spot { of: wave, class: "wave", ink: true,
                svg { view_box: "0 0 100 36", preserve_aspect_ratio: "none",
                    path { d: WAVE, fill: "none", stroke: "currentColor", stroke_width: "2.4" }
                }
            }
        }
    }
}

/// Главное окно REAPER в цветах темы.
#[component]
pub fn ColorsPage() -> Element {
    let rows = [
        ("col_tr1_bg", "col_seltrack2", "col_tcp_text", "Drums"),
        ("col_tr2_bg", "col_seltrack2", "col_tcp_text", "Bass"),
        ("selcol_tr1_bg", "col_seltrack", "col_tcp_textsel", "Vocals"),
    ];
    rsx! {
        div { class: "desk",
            div { class: "mock",
                Spot { of: "col_main_bg2", class: "bar",
                    Spot { of: "col_main_text2", class: "word", ink: true, "File  Edit  View" }
                    Spot { of: "col_toolbar_text", class: "word", ink: true, "Toolbar" }
                    Spot { of: "col_toolbar_text_on", class: "word", ink: true, "Toolbar" }
                    Spot { of: "toolbararmed_color", class: "word", ink: true, "Armed" }
                }
                Spot { of: "region_lane_bg", class: "lane",
                    Spot { of: "region", class: "region",
                        Spot { of: "region_lane_text", class: "word", ink: true, "Verse" }
                    }
                    Spot { of: "marker", class: "marker" }
                }
                Spot { of: "col_tl_bg", class: "ruler",
                    Spot { of: "col_tl_bgsel2", class: "loop" }
                    Spot { of: "col_tl_fg", class: "ticks", ink: true, "1.1    2.1    3.1    4.1    5.1" }
                }
                Spot { of: "col_tracklistbg", class: "tracks",
                    for (_ , back , ink , name) in rows {
                        Spot { key: "{name}", of: back, class: "track",
                            Spot { of: ink, class: "word", ink: true, {name} }
                        }
                    }
                }
                Spot { of: "col_arrangebg", class: "arrange",
                    for (back , _ , _ , name) in rows {
                        Spot { key: "{name}", of: back, class: "line" }
                    }
                    Spot { of: "col_gridlines2", class: "grid bar-line" }
                    Spot { of: "col_gridlines3", class: "grid beat-line" }
                    Clip { back: "col_mi_bg", label: "col_mi_label", wave: "col_tr1_peaks", place: "one" }
                    Clip { back: "col_tr1_itembgsel", label: "col_mi_label_sel", wave: "col_tr1_ps2", place: "two" }
                    Spot { of: "col_env2", class: "envelope", ink: true,
                        svg { view_box: "0 0 100 20", preserve_aspect_ratio: "none",
                            path { d: "M0 15 30 5 60 12 100 3", fill: "none", stroke: "currentColor", stroke_width: "1.2" }
                        }
                    }
                    Spot { of: "col_cursor", class: "cursor edit" }
                    Spot { of: "playcursor_color", class: "cursor play" }
                }
                Spot { of: "docker_bg", class: "docker",
                    Spot { of: "docker_selface", class: "tab",
                        Spot { of: "docker_text_sel", class: "word", ink: true, "MIDI" }
                    }
                    Spot { of: "docker_unselface", class: "tab",
                        Spot { of: "docker_text", class: "word", ink: true, "Mixer" }
                    }
                }
                Spot { of: "midi_trackbg1", class: "midi",
                    Spot { of: "midi_rulerbg", class: "midi-ruler",
                        Spot { of: "midi_rulerfg", class: "word", ink: true, "1    2    3    4" }
                    }
                    Spot { of: "midi_trackbg2", class: "sharp first" }
                    Spot { of: "midi_trackbg2", class: "sharp second" }
                    Spot { of: "midi_grid2", class: "grid bar-line" }
                    Spot { of: "midi_notebg", class: "note one" }
                    Spot { of: "midi_notebg", class: "note two" }
                    Spot { of: "midi_notefg", class: "note three" }
                }
                Spot { of: "genlist_bg", class: "list",
                    Spot { of: "genlist_fg", class: "cell", ink: true, "Kick.wav" }
                    Spot { of: "genlist_selbg", class: "cell",
                        Spot { of: "genlist_selfg", class: "word", ink: true, "Snare.wav" }
                    }
                    Spot { of: "genlist_grid", class: "divider" }
                    Spot { of: "genlist_hilite", class: "cell", ink: true, "Vocals.wav" }
                }
                Spot { of: "col_trans_bg", class: "status",
                    Spot { of: "col_trans_fg", class: "word", ink: true, "3.1.00  [Playing]" }
                    Spot { of: "col_vuintcol", class: "meter",
                        Spot { of: "col_vubot", class: "low" }
                        Spot { of: "col_vumid", class: "mid" }
                        Spot { of: "col_vutop", class: "high" }
                    }
                }
            }
            p { class: "hint",
                {t(
                    "Цвета выводятся из палитры. Нажмите часть окна, чтобы задать ей свой цвет.",
                    "The colors come from the palette. Click a part of the window to give it its own color.",
                )}
            }
        }
    }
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

/// Цвета выбранной области или найденные по названию.
#[component]
pub fn ColorList() -> Element {
    let editor = editor();
    let mut search = editor.search;
    let current = search.read().clone();
    let text = current.text.trim().to_lowercase();
    let has_key = |key: &ColorKey| current.key == Some(key.key.as_str());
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
    let mut keys: Vec<&'static ColorKey> = color_keys().iter().filter(is_shown).collect();
    // Выбранный на образце цвет — первым, чтобы его не искать.
    keys.sort_by_key(|key| !has_key(key));
    let name = t("Найти цвет", "Find a color");
    rsx! {
        section {
            input {
                r#type: "text",
                "aria-label": name,
                placeholder: name,
                value: "{current.text}",
                oninput: move |event| search.write().text = event.value(),
            }
        }
        section {
            if text.is_empty() {
                h2 { {signs::area(current.area)} }
            }
            for key in keys.iter().copied() {
                KeyField { key: "{key.key}", of: key.key.as_str(), chosen: has_key(key) }
            }
            if keys.is_empty() {
                p { class: "hint", {t("Такого цвета нет.", "There is no such color.")} }
            }
        }
    }
}

#[component]
fn KeyField(of: &'static str, chosen: bool) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    let known = color_key(of);
    let names = known.and_then(|key| key.names.as_ref());
    let own = project.colors.get(of).copied();
    let shown = known.and_then(|key| project.window_color(key));
    let name = names.map_or(of, |(russian, english)| {
        t(russian.as_str(), english.as_str())
    });
    rsx! {
        div { class: "property", "data-color": of, "data-chosen": "{chosen}",
            PaintField {
                name,
                opaque: true,
                value: own.or(shown.map(Paint::solid)),
                source: if own.is_some() { Source::Own } else { Source::Inherited },
                onchange: move |paint| {
                    editor
                        .continue_theme(
                            &format!("color {of}"),
                            |project| {
                                project.colors.insert(of.to_owned(), paint);
                            },
                        );
                },
            }
            if own.is_some() {
                IconButton {
                    name: t("Вернуть цвет палитры", "Back to the palette color"),
                    drawing: icon::RESET,
                    onclick: move |()| {
                        editor.change(|project| {
                            project.colors.remove(of);
                        });
                    },
                }
            }
        }
    }
}
