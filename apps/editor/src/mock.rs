//! Части окна REAPER, которые рисует он сам: тема задаёт им только цвета.
//!
//! Из них собраны образец на странице цветов и общий холст.

use catalog::SCROLLBAR;
use dioxus::prelude::*;
use preview::{Cover, Curve, ScrollBar, Voice, notes, outline, peaks};
use project::{Project, color_key};
use theme_io::Color;

use crate::buttons::WindowButton;
use crate::colors::key_name;
use crate::editor::editor;
use crate::midi::{MidiEditor, MidiModes};
use crate::signs;
use crate::stage::Page;
use crate::swap::Goal;
use crate::text::t;

/// Цвет ключа для стилей окна.
fn css(project: &Project, key: &str) -> String {
    let color = color_key(key).and_then(|key| project.window_color(key));
    color.map_or_else(String::new, |color| color.to_string())
}

fn use_css(of: &'static str) -> Memo<String> {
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
    children: Element,
) -> Element {
    let editor = editor();
    let color = use_css(of);
    let chosen = use_memo(use_reactive!(|(of,)| {
        let is_open = editor.stage.read().page == Page::Colors;
        is_open && editor.search.read().key == Some(of)
    }));
    let color = tint.map_or_else(&*color, |tint| tint.to_string());
    let paint = if ink { "color" } else { "background" };
    rsx! {
        div {
            class: "spot {class}",
            "data-key": of,
            "data-chosen": "{chosen}",
            title: color_key(of).map(key_name),
            style: "{paint}:{color};{place}",
            onclick: move |event| {
                event.stop_propagation();
                editor.focus_color(of);
            },
            oncontextmenu: move |event| {
                editor.focus_color(whole.unwrap_or(of));
                editor.open_menu(&event, None);
            },
            {children}
        }
    }
}

/// Запись, волну которой показывает клип.
#[derive(Clone, Copy, PartialEq)]
pub struct Recording {
    pub voice: Voice,
    pub take: u32,
    /// Длина: по столбцу волны на пиксель холста.
    pub columns: usize,
    /// Это клип MIDI: вместо волны в нём ноты.
    pub midi: bool,
}

/// Волна во всё место, которое ей отвели.
#[component]
pub fn Wave(
    recording: Recording,
    /// Цвет края, если он свой.
    edge: Option<String>,
) -> Element {
    let path = use_memo(use_reactive!(|(recording,)| {
        let Recording {
            voice,
            take,
            columns,
            midi,
        } = recording;
        match midi {
            true => notes(take, columns),
            false => outline(&peaks(voice, take, columns)),
        }
    }));
    rsx! {
        svg {
            view_box: "0 0 {recording.columns} 100",
            preserve_aspect_ratio: "none",
            path { d: "{path}", stroke: edge }
        }
    }
}

/// Клип: цвет, форма поверх него и волна. REAPER рисует волну последней и до
/// самого края клипа.
#[component]
pub fn Clip(
    /// Название внутри клипа.
    name: Option<&'static str>,
    recording: Recording,
    #[props(default)] selected: bool,
    #[props(default)] class: &'static str,
    #[props(default)] place: String,
    tint: Option<Color>,
) -> Element {
    let gallery = editor().gallery;
    let gallery = gallery.read();
    let (back, label, image) = match selected {
        false => ("col_mi_bg", "col_mi_label", "item_bg"),
        true => ("col_tr1_itembgsel", "col_mi_label_sel", "item_bg_sel"),
    };
    let (wave, edge) = match selected {
        false => ("col_tr1_peaks", "col_peaksedge"),
        true => ("col_tr1_ps2", "col_peaksedgesel"),
    };
    let edge = use_css(edge);
    rsx! {
        Spot { of: back, class: "clip {class}", place, tint,
            if let Ok(gallery) = gallery.as_ref() {
                Cover { image, gallery: gallery.clone() }
            }
            Spot {
                of: wave,
                class: if recording.midi { "wave notes" } else { "wave" },
                ink: true,
                whole: back,
                Wave { recording, edge: edge() }
            }
            if let Some(name) = name {
                Spot { of: label, class: "clip-name", ink: true, whole: back, {name} }
            }
        }
    }
}

/// Клип на дорожке вместе со строкой названия и кнопками. Их место задаёт сам
/// REAPER, темой его не сдвинуть; числа измерены в REAPER 7.84.
#[component]
pub fn LaneClip(
    name: &'static str,
    recording: Recording,
    selected: bool,
    place: String,
    tint: Option<Color>,
) -> Element {
    let editor = editor();
    let is_inside = editor.stage.read().names_inside;
    let label = match (is_inside, selected) {
        (false, false) => "col_mi_label_float",
        (false, true) => "col_mi_label_float_sel",
        (true, false) => "col_mi_label",
        (true, true) => "col_mi_label_sel",
    };
    let whole = if selected {
        "col_tr1_itembgsel"
    } else {
        "col_mi_bg"
    };
    rsx! {
        div { class: "clip-place", "data-inside": "{is_inside}", style: "{place}",
            div { class: "clip-head",
                // Ручка громкости клипа: её REAPER рисует сам.
                i { class: "gain" }
                WindowButton { name: "item_mute_off" }
                WindowButton { name: "item_fx_off" }
                Spot { of: label, class: "clip-name", ink: true, whole, {name} }
            }
            Clip { recording, selected, tint }
        }
    }
}

/// Меню и подписи тулбара.
#[component]
pub fn MenuBar() -> Element {
    rsx! {
        Spot { of: "col_main_bg2", class: "bar",
            Spot { of: "col_main_text2", class: "word", ink: true, "File  Edit  View" }
            Spot { of: "col_toolbar_text", class: "word", ink: true, "Toolbar" }
            Spot { of: "col_toolbar_text_on", class: "word", ink: true, "Toolbar" }
            Spot { of: "toolbararmed_color", class: "word", ink: true, "Armed" }
        }
    }
}

/// Такты на линейке и их время при 120 ударах в минуту.
const BARS: [(&str, &str); 4] = [
    ("1.1", "0:00.000"),
    ("2.1", "0:02.000"),
    ("3.1", "0:04.000"),
    ("4.1", "0:06.000"),
];
/// Шаг тактов в процентах ширины: линии сетки стоят на тех же местах.
const BAR_STEP: f32 = 25.0;

/// Регионы, маркеры и линейка времени.
#[component]
pub fn Timeline() -> Element {
    rsx! {
        Spot { of: "region_lane_bg", class: "lane",
            Spot { of: "region", class: "region",
                Spot { of: "region_lane_text", class: "word", ink: true, "Verse" }
            }
            Spot { of: "marker", class: "marker" }
        }
        Spot { of: "col_tl_bg", class: "ruler",
            Spot { of: "col_tl_bgsel2", class: "loop" }
            for (index , (bar , time)) in BARS.into_iter().enumerate() {
                Spot {
                    key: "{bar}",
                    of: "col_tl_fg",
                    class: "tick",
                    ink: true,
                    place: "left:{index as f32 * BAR_STEP}%",
                    b { {bar} }
                    small { {time} }
                }
            }
        }
    }
}

/// Полоса прокрутки аранжировки: щелчок открывает её вид.
#[component]
pub fn Scrollbar(#[props(default)] vertical: bool) -> Element {
    let editor = editor();
    let is_chosen = use_memo(move || {
        let is_open = editor.stage.read().page == Page::Buttons;
        is_open && editor.picture.read().as_deref() == Some(SCROLLBAR)
    });
    let gallery = editor.gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    rsx! {
        div {
            class: if vertical { "scroll along" } else { "scroll across" },
            "data-image": SCROLLBAR,
            "data-chosen": "{is_chosen}",
            title: signs::window_image(SCROLLBAR),
            onclick: move |event| {
                event.stop_propagation();
                editor.focus_button(SCROLLBAR);
            },
            oncontextmenu: move |event| {
                editor.focus_button(SCROLLBAR);
                editor.open_menu(&event, Some(Goal::Button(SCROLLBAR.to_owned())));
            },
            ScrollBar { gallery: gallery.clone(), vertical }
        }
    }
}

/// Огибающая: ровные участки, спады и подъём, записанный движением фейдера.
const ENVELOPE: Curve = Curve(&[
    (0.0, 14.0),
    (5.0, 14.0),
    (9.0, 50.0),
    (21.0, 50.0),
    (27.0, 26.0),
    (41.0, 26.0),
    (48.0, 56.0),
    (57.0, 56.0),
    (58.5, 51.0),
    (60.0, 45.0),
    (61.5, 38.0),
    (63.0, 30.0),
    (64.5, 22.0),
    (66.0, 15.0),
    (67.5, 11.0),
    (69.0, 13.0),
    (70.5, 20.0),
    (72.0, 30.0),
    (73.5, 41.0),
    (75.0, 52.0),
    (76.5, 61.0),
    (76.9, 44.0),
    (93.0, 44.0),
    (96.0, 12.0),
    (100.0, 12.0),
]);

/// Линия огибающей на её дорожке.
#[component]
pub fn EnvelopeLine(
    /// Ключ цвета дорожки: он виден внутри точек.
    ground: &'static str,
) -> Element {
    let ground = use_css(ground);
    rsx! {
        Spot { of: "col_env2", class: "envelope", ink: true,
            svg { view_box: "0 0 100 100", preserve_aspect_ratio: "none",
                path { class: "area", d: ENVELOPE.area() }
                path { class: "line", d: ENVELOPE.line() }
                path { class: "dot", d: ENVELOPE.dots() }
                path { class: "hole", d: ENVELOPE.dots(), style: "stroke:{ground}" }
            }
        }
    }
}

/// Сетка под клипами.
#[component]
pub fn Grid() -> Element {
    rsx! {
        Spot { of: "col_gridlines2", class: "grid bar-line" }
        Spot { of: "col_gridlines3", class: "grid beat-line" }
    }
}

/// Курсоры правки и воспроизведения.
#[component]
pub fn Cursors() -> Element {
    rsx! {
        Spot { of: "col_cursor", class: "cursor edit" }
        Spot { of: "playcursor_color", class: "cursor play" }
    }
}

/// Вкладки нижней панели.
#[component]
pub fn DockTabs(chosen: &'static str, other: &'static str) -> Element {
    rsx! {
        Spot { of: "docker_bg", class: "docker",
            Spot { of: "docker_selface", class: "tab",
                Spot { of: "docker_text_sel", class: "word", ink: true, {chosen} }
            }
            Spot { of: "docker_unselface", class: "tab",
                Spot { of: "docker_text", class: "word", ink: true, {other} }
            }
        }
    }
}

/// Список файлов.
#[component]
pub fn Files() -> Element {
    rsx! {
        Spot { of: "genlist_bg", class: "list",
            Spot { of: "genlist_fg", class: "cell", ink: true, "Kick.wav" }
            Spot { of: "genlist_selbg", class: "cell",
                Spot { of: "genlist_selfg", class: "word", ink: true, "Snare.wav" }
            }
            Spot { of: "genlist_grid", class: "divider" }
            Spot { of: "genlist_hilite", class: "cell", ink: true, "Vocals.wav" }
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
    let sample = |voice| Recording {
        voice,
        take: 1,
        columns: 220,
        midi: false,
    };
    rsx! {
        div { class: "desk",
            div { class: "mock parts",
                MenuBar {}
                Timeline {}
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
                    Grid {}
                    Clip { name: "Drums 01", class: "one", recording: sample(Voice::Drums) }
                    Clip {
                        name: "Vocals 01",
                        class: "two",
                        recording: sample(Voice::Vocals),
                        selected: true,
                    }
                    EnvelopeLine { ground: "col_tr2_bg" }
                    Cursors {}
                }
                DockTabs { chosen: "MIDI", other: "Mixer" }
                MidiEditor {}
                Files {}
                MidiModes {}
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
