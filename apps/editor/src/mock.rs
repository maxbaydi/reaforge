//! Части окна REAPER, которые рисует он сам: тема задаёт им только цвета.
//!
//! Из них собраны образец на странице цветов и общий холст.

use catalog::{View, window_image};
use dioxus::prelude::*;
use preview::{Cover, Curve, ScrollBar, Thumb, Voice, notes, outline, peaks, rectified};
use theme_io::Color;

use crate::buttons::WindowButton;
use crate::editor::editor;
use crate::midi::{MidiEditor, MidiModes};
use crate::reaper;
use crate::signs;
use crate::spot::{Spot, use_css};
use crate::stage::Page;
use crate::swap::Goal;
use crate::text::t;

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
    let editor = editor();
    // Обычная волна или выпрямленная — настройка самого REAPER.
    let is_rectified = editor.document.read().project().view(View::Peaks).id == reaper::RECTIFIED;
    let path = use_memo(use_reactive!(|(recording, is_rectified)| {
        let Recording {
            voice,
            take,
            columns,
            midi,
        } = recording;
        match (midi, is_rectified) {
            (true, _) => notes(take, columns),
            (false, true) => rectified(&peaks(voice, take, columns)),
            (false, false) => outline(&peaks(voice, take, columns)),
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
    let document = editor.document.read();
    let project = document.project();
    // Место названия и кнопки клипа — настройки самого REAPER.
    let name_place = project.view(View::ClipName).id;
    let is_inside = name_place == reaper::INSIDE;
    let has_name = name_place != reaper::HIDDEN;
    let has_buttons = project.view(View::ClipButtons).id != reaper::HIDDEN;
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
                if has_buttons {
                    // Ручка громкости клипа: её REAPER рисует сам.
                    i { class: "gain" }
                    WindowButton { name: "item_mute_off" }
                    WindowButton { name: "item_fx_off" }
                }
                if has_name {
                    Spot { of: label, class: "clip-name", ink: true, whole, {name} }
                }
            }
            Clip { recording, selected, tint }
            if selected {
                SelectedMark {}
            }
        }
    }
}

/// Метка на углу выделенного клипа, если тема её задаёт.
#[component]
fn SelectedMark() -> Element {
    const IMAGE: &str = "item_seldot";
    let gallery = editor().gallery;
    let gallery = gallery.read();
    let Some(gallery) = gallery
        .as_ref()
        .ok()
        .filter(|gallery| gallery.is_own(IMAGE))
    else {
        return rsx! {};
    };
    let size = window_image(IMAGE).map(|known| (known.width, known.height));
    rsx! {
        div {
            class: "selected-mark",
            "data-image": IMAGE,
            title: signs::window_image(IMAGE),
            onclick: move |event| {
                event.stop_propagation();
                editor().focus_button(IMAGE);
            },
            Thumb { image: IMAGE, gallery: gallery.clone(), size }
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
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    // Единицы линейки — настройки самого REAPER.
    let unit = project.view(View::RulerUnit).id;
    let has_second = unit != reaper::TIME && project.view(View::RulerSecond).id != reaper::NONE;
    let label = |bar: &'static str, time: &'static str| match unit {
        reaper::TIME => time,
        reaper::BARS_MINIMAL => bar.split_once('.').map_or(bar, |(whole, _)| whole),
        _ => bar,
    };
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
                    b { {label(bar, time)} }
                    if has_second {
                        small { {time} }
                    }
                }
            }
        }
    }
}

/// Полоса прокрутки: щелчок открывает её вид.
#[component]
pub fn Scrollbar(
    /// Её картинка: у аранжировки и у редактора MIDI они разные.
    image: &'static str,
    #[props(default)] vertical: bool,
) -> Element {
    let editor = editor();
    let is_chosen = use_memo(move || {
        let is_open = editor.stage.read().page == Page::Buttons;
        is_open && editor.picture.read().as_deref() == Some(image)
    });
    let gallery = editor.gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    rsx! {
        div {
            class: if vertical { "scroll along" } else { "scroll across" },
            "data-image": image,
            "data-chosen": "{is_chosen}",
            title: signs::window_image(image),
            onclick: move |event| {
                event.stop_propagation();
                editor.focus_button(image);
            },
            oncontextmenu: move |event| {
                editor.focus_button(image);
                editor.open_menu(&event, Some(Goal::Button(image.to_owned())));
            },
            ScrollBar { image, gallery: gallery.clone(), vertical }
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

/// Сетка дорожки. Её линии лежат под клипами, а поверх клипов REAPER рисует их,
/// пока в его настройках сетка не убрана вниз: для этого у дорожки есть вторая
/// сетка, `over`, которая щелчков не принимает.
#[component]
pub fn Grid(#[props(default)] over: bool) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    let is_hidden = project.view(View::GridLines).id == reaper::HIDDEN;
    if is_hidden || over && project.view(View::GridOrder).id != reaper::OVER {
        return rsx! {};
    }
    let style = if project.view(View::GridStyle).id == reaper::DOTTED {
        "dotted"
    } else {
        ""
    };
    let lines = rsx! {
        Spot { of: "col_gridlines2", class: "grid bar-line {style}" }
        Spot { of: "col_gridlines3", class: "grid beat-line {style}" }
    };
    if over {
        rsx! {
            div { class: "grid-over", "aria-hidden": "true", {lines} }
        }
    } else {
        lines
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
            Spot { of: "docker_selface", class: "tab", picture: "tab_down_sel",
                Spot { of: "docker_text_sel", class: "word", ink: true, {chosen} }
            }
            Spot { of: "docker_unselface", class: "tab", picture: "tab_down",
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
