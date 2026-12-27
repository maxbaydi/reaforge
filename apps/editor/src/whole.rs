//! Всё окно REAPER на одном холсте: любую его часть можно выбрать и поменять, видя
//! её рядом с остальными.

use catalog::{Panel, View};
use dioxus::prelude::*;
use preview::Voice;

use crate::buttons::{ButtonSections, WindowButton};
use crate::editor::editor;
use crate::midi::{MIDI_TOOLBAR, MidiEditor, MidiModes};
use crate::mock::{
    Cursors, DockTabs, EnvelopeLine, Files, Grid, LaneClip, MenuBar, Recording, Scrollbar,
    Timeline, Wave,
};
use crate::reaper;
use crate::scene::arrange;
use crate::spot::Spot;
use crate::stage::TRACKS;
use crate::stand::Stand;
use crate::text::t;

/// Кнопки главного тулбара, как в REAPER: часть включена, часть нет.
const TOOLBAR: [&str; 14] = [
    "toolbar_new",
    "toolbar_load",
    "toolbar_save",
    "toolbar_projprop",
    "toolbar_undo",
    "toolbar_redo",
    "toolbar_metro_off",
    "toolbar_xfade_on",
    "toolbar_group_off",
    "toolbar_ripple_off",
    "toolbar_envitem_on",
    "toolbar_grid_on",
    "toolbar_snap_on",
    "toolbar_lock_off",
];

/// Кнопки, которые уже стоят на холсте: в списке под ним их не повторяют.
const ON_CANVAS: [&str; TOOLBAR.len() + MIDI_TOOLBAR.len()] = {
    let mut all = [""; TOOLBAR.len() + MIDI_TOOLBAR.len()];
    let mut index = 0;
    while index < TOOLBAR.len() {
        all[index] = TOOLBAR[index];
        index += 1;
    }
    while index < all.len() {
        all[index] = MIDI_TOOLBAR[index - TOOLBAR.len()];
        index += 1;
    }
    all
};

/// Строка колонки треков и её дорожка в аранжировке.
struct Lane {
    panel: Panel,
    example: usize,
    /// Цвет дорожки.
    back: &'static str,
    clips: &'static [Placed],
}

/// Клип на дорожке: начало и длина в процентах её ширины.
struct Placed {
    name: &'static str,
    recording: Recording,
    start: u8,
    length: u8,
    selected: bool,
}

/// Столбцов волны на один процент дорожки: при обычной ширине окна — по столбцу на
/// пиксель.
const DENSITY: usize = 6;

const fn clip(
    name: &'static str,
    (voice, take): (Voice, u32),
    (start, length): (u8, u8),
    selected: bool,
) -> Placed {
    Placed {
        name,
        recording: Recording {
            voice,
            take,
            columns: length as usize * DENSITY,
            midi: false,
        },
        start,
        length,
        selected,
    }
}

/// Клип MIDI: в нём ноты, а не волна.
const fn midi_clip(name: &'static str, take: u32, place: (u8, u8)) -> Placed {
    let mut placed = clip(name, (Voice::Bass, take), place, false);
    placed.recording.midi = true;
    placed
}

impl Placed {
    /// Место на дорожке для стилей окна.
    fn place(&self) -> String {
        format!("left:{}%;width:{}%", self.start, self.length)
    }
}

const LANES: [Lane; 5] = [
    Lane {
        panel: Panel::MasterTrack,
        example: 0,
        back: "col_arrangebg",
        clips: &[],
    },
    Lane {
        panel: Panel::Track,
        example: 0,
        back: "col_tr1_bg",
        clips: &[
            clip("Drums 01", (Voice::Drums, 1), (5, 37), false),
            clip("Drums 02", (Voice::Drums, 2), (42, 28), false),
        ],
    },
    Lane {
        panel: Panel::Track,
        example: 1,
        back: "col_tr2_bg",
        clips: &[
            clip("Bass 01", (Voice::Bass, 1), (16, 30), false),
            midi_clip("Bass MIDI", 1, (48, 26)),
        ],
    },
    Lane {
        panel: Panel::Envelope,
        example: 0,
        back: "col_tr2_bg",
        clips: &[],
    },
    Lane {
        panel: Panel::Track,
        example: 2,
        back: "selcol_tr1_bg",
        clips: &[
            clip("Vocals 01", (Voice::Vocals, 1), (5, 30), true),
            clip("Vocals 02", (Voice::Vocals, 2), (39, 34), false),
        ],
    },
];

#[component]
pub fn Whole() -> Element {
    let editor = editor();
    let size = use_memo(move || {
        let stage = editor.stage.read();
        (stage.width(), stage.zoom())
    });
    let (width, zoom) = size();
    // Место транспорта — настройка самого REAPER.
    let document = editor.document.read();
    let project = document.project();
    // Над линейкой REAPER ставит транспорт так же высоко, как вверху окна.
    let transport = match project.view(View::TransportPlace).id {
        reaper::ABOVE_RULER => reaper::TOP,
        place => place,
    };
    let tracks = project.view(View::TracksSide).id;
    let master = project.view(View::MixerMaster).id;
    rsx! {
        div {
            class: "desk whole",
            style: "--zoom:{zoom}",
            // Щелчок мимо снимает выбор.
            onclick: move |_| editor.select(Vec::new()),
            oncontextmenu: move |event| event.prevent_default(),
            p { class: "hint",
                {t(
                    "Нажмите любую часть окна, чтобы поменять её. Правая кнопка — цвета и быстрые настройки.",
                    "Click any part of the window to change it. Right-click for colors and quick settings.",
                )}
            }
            div { class: "reaper parts", style: "width:{width}px",
                MenuBar {}
                if transport == reaper::TOP {
                    Stand { panel: Panel::Transport }
                }
                div { class: "middle", "data-tracks": tracks,
                    Spot { of: "col_tracklistbg", class: "column",
                        // Главный тулбар REAPER держит над треками, в два ряда.
                        Spot { of: "col_main_bg2", class: "toolbar", picture: "toolbar_bg",
                            for name in TOOLBAR {
                                WindowButton { key: "{name}", name }
                            }
                        }
                        for lane in &LANES {
                            Stand {
                                key: "{lane.panel:?}{lane.example}",
                                panel: lane.panel,
                                example: lane.example,
                            }
                        }
                    }
                    div { class: "timeline",
                        Timeline {}
                        div { class: "view",
                            Spot { of: "col_arrangebg", class: "arrange",
                                for index in 0..LANES.len() {
                                    LaneView { key: "{index}", index }
                                }
                                Cursors {}
                            }
                            Scrollbar { image: "scrollbar_2", vertical: true }
                            Scrollbar { image: "scrollbar_2" }
                        }
                    }
                }
                // Транспорт стоит под аранжировкой, над нижней панелью, пока в REAPER
                // его не переставили к краю окна.
                if transport != reaper::TOP && transport != reaper::BOTTOM {
                    Stand { panel: Panel::Transport }
                }
                div { class: "dock",
                    Spot { of: "col_mixerbg", class: "strips master-{master}",
                        Stand { panel: Panel::MasterMixer }
                        for example in 0..TRACKS {
                            Stand { key: "{example}", panel: Panel::Mixer, example }
                        }
                    }
                    div { class: "aside",
                        MidiEditor {}
                        Files {}
                    }
                }
                // Два других вида редактора MIDI: список событий и ноты.
                MidiModes {}
                DockTabs { chosen: "Mixer", other: "MIDI" }
                if transport == reaper::BOTTOM {
                    Stand { panel: Panel::Transport }
                }
            }
            div { class: "windows",
                ButtonSections { except: &ON_CANVAS }
            }
        }
    }
}

/// Дорожка напротив своей панели: той же высоты.
#[component]
fn LaneView(index: usize) -> Element {
    let editor = editor();
    let Lane {
        panel,
        example,
        back,
        clips,
    } = &LANES[index];
    let look = use_memo(move || {
        let stage = editor.stage.read();
        let Lane { panel, example, .. } = &LANES[index];
        let (state, _) = arrange(&stage, &editor.boards.read(), *panel, *example);
        let is_track = *panel == Panel::Track;
        let tint = is_track.then(|| stage.clip_color(*example)).flatten();
        (state.height * stage.magnification(), tint)
    });
    let (height, tint) = look();
    rsx! {
        div { class: "row-lane", "data-lane": "{panel:?}{example}", style: "height:{height}px",
            Spot { of: back, class: "ground" }
            Grid {}
            for placed in clips.iter() {
                LaneClip {
                    key: "{placed.name}",
                    name: placed.name,
                    recording: placed.recording,
                    selected: placed.selected,
                    place: placed.place(),
                    tint,
                }
            }
            Grid { over: true }
            if *panel == Panel::Envelope {
                // Под огибающей REAPER повторяет бледную волну её трека.
                for placed in LANES[index - 1].clips {
                    div { key: "{placed.name}", class: "echo", style: placed.place(),
                        Wave { recording: placed.recording }
                    }
                }
                EnvelopeLine { ground: back }
            }
        }
    }
}
