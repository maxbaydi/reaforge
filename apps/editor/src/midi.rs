//! Редактор MIDI на холсте. Какой цвет темы красит какую его часть, снято с
//! REAPER 7.84: каждому ключу дали свой цвет и посмотрели, где он появился.

use dioxus::prelude::*;

use crate::buttons::WindowButton;
use crate::editor::editor;
use crate::midi_list::MidiList;
use crate::mock::Scrollbar;
use crate::score::MidiScore;
use crate::spot::Spot;

/// Кнопки тулбара редактора MIDI.
pub const MIDI_TOOLBAR: [&str; 10] = [
    "toolbar_midi_mode_piano_roll",
    "toolbar_midi_mode_named_notes",
    "toolbar_midi_mode_event_list",
    "toolbar_midi_mode_musical_notation",
    "toolbar_midi_itemsel_on",
    "toolbar_midi_tracksel_off",
    "toolbar_filter_off",
    "toolbar_quant_off",
    "toolbar_midi_step",
    "toolbar_dock_off",
];

/// Верхняя нота на экране и число рядов под ней.
const TOP: u8 = 67;
const ROWS: u8 = 14;
/// До с подписью: над её нижним краем проходит граница октавы.
pub const MIDDLE_C: u8 = 60;
const OCTAVE: u8 = 12;
const SHARPS: [u8; 5] = [1, 3, 6, 8, 10];
const WHITE_KEY: &str = "piano_white_key";
/// Ширина чёрной клавиши в процентах клавиатуры.
const BLACK_KEY: f32 = 58.0;

/// Такты на экране и доли такта: сетка стоит на каждой восьмой.
pub const BARS: u8 = 3;
pub const FIRST_BAR: u8 = 2;
pub const BEATS: u8 = 4;
pub const STEPS_IN_BEAT: u8 = 2;
pub const STEPS: u8 = BARS * BEATS * STEPS_IN_BEAT;
/// Часть экрана слева от начала клипа, в процентах.
const OUTSIDE: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Plain,
    Selected,
    Muted,
}

impl State {
    /// Цвет ноты и её столбика на дорожке Velocity.
    fn key(self) -> &'static str {
        match self {
            Self::Plain => "midi_notebg",
            Self::Selected => "midi_notefg",
            Self::Muted => "midi_notemute",
        }
    }
}

/// Нота: высота, начало и длина в восьмых, сила нажатия в процентах.
pub struct Note {
    pub pitch: u8,
    pub start: u8,
    pub length: u8,
    pub velocity: u8,
    pub state: State,
}

const fn note(pitch: u8, start: u8, velocity: u8, state: State) -> Note {
    Note {
        pitch,
        start,
        length: 2,
        velocity,
        state,
    }
}

pub const NOTES: [Note; 12] = [
    note(55, 0, 72, State::Plain),
    note(57, 2, 64, State::Plain),
    note(59, 4, 80, State::Plain),
    note(61, 6, 88, State::Selected),
    note(62, 8, 76, State::Selected),
    note(64, 10, 60, State::Plain),
    note(66, 12, 70, State::Muted),
    note(67, 14, 92, State::Plain),
    note(64, 16, 68, State::Plain),
    note(60, 18, 84, State::Plain),
    note(57, 20, 58, State::Plain),
    note(55, 22, 74, State::Plain),
];
/// Выделение времени и курсор правки, в восьмых.
pub const SELECTION: (f32, f32) = (9.0, 13.0);
pub const CURSOR: f32 = 7.0;

pub fn is_sharp(pitch: u8) -> bool {
    SHARPS.contains(&(pitch % OCTAVE))
}

/// Верх ряда этой ноты в процентах высоты.
fn top(pitch: u8) -> f32 {
    f32::from(TOP - pitch) * row_height()
}

fn row_height() -> f32 {
    100.0 / f32::from(ROWS)
}

/// Место восьмой по горизонтали в процентах ширины.
fn left(step: f32) -> f32 {
    OUTSIDE + step * (100.0 - OUTSIDE) / f32::from(STEPS)
}

fn pitches() -> impl Iterator<Item = u8> {
    (0..ROWS).map(|row| TOP - row)
}

/// Выбрана ли хоть одна нота этой высоты: такой ряд REAPER подсвечивает.
fn is_chosen(pitch: u8) -> bool {
    let mut notes = NOTES.iter();
    notes.any(|note| note.pitch == pitch && note.state == State::Selected)
}

#[component]
pub fn MidiEditor() -> Element {
    rsx! {
        div { class: "midi-editor",
            Spot { of: "col_main_bg2", class: "tools",
                for name in MIDI_TOOLBAR {
                    WindowButton { key: "{name}", name }
                }
            }
            Spot { of: "midi_leftbg", class: "left",
                Boxes {}
                Piano {}
                i {}
                div { class: "lane-buttons",
                    Boxes {}
                    Spot { of: "midi_ccbut", class: "lane-button", ink: true,
                        b { "+" }
                        Spot { of: "midi_ccbut_text", class: "word", ink: true, "Velocity" }
                        Spot { of: "midi_ccbut_arrow", class: "word", ink: true, "›" }
                    }
                }
            }
            Ruler {}
            Roll {}
            div { class: "strip" }
            Velocities {}
            Scrollbar { image: "scrollbar_3", vertical: true }
            Scrollbar { image: "scrollbar_3" }
            Spot { of: "col_main_bg2", class: "foot",
                Spot { of: "col_main_text2", class: "word", ink: true, "Grid:" }
                i { "1/32" }
                Spot { of: "col_main_text2", class: "word", ink: true, "Notes:" }
                i { "Grid" }
                Spot { of: "col_main_text2", class: "word", ink: true, "Color:" }
                i { "Velocity" }
            }
        }
    }
}

/// Два других вида редактора MIDI рядом: список событий и ноты.
#[component]
pub fn MidiModes() -> Element {
    rsx! {
        div { class: "midi-modes",
            MidiList {}
            MidiScore {}
        }
    }
}

/// Тёмные поля в углах левой части: их цвет от темы не зависит.
#[component]
fn Boxes() -> Element {
    rsx! {
        div { class: "boxes",
            i {}
            i {}
        }
    }
}

/// Белые клавиши, которые видно на экране: верх и высота в процентах. Нарисованную
/// клавишу REAPER ставит не по рядам нот: от до до ми три белые клавиши делят
/// поровну пять рядов, от фа до си четыре — семь.
fn white_keys() -> impl Iterator<Item = (f32, f32)> {
    /// Нижний ряд части октавы, число её рядов и белых клавиш.
    const PARTS: [(u8, u8, u8); 2] = [(0, 5, 3), (5, 7, 4)];
    let lowest = TOP + 1 - ROWS;
    let octaves = lowest / OCTAVE..=TOP / OCTAVE;
    let parts = octaves.flat_map(|octave| {
        PARTS.map(move |(start, rows, keys)| (octave * OCTAVE + start, rows, keys))
    });
    let keys = parts.flat_map(|(start, rows, keys)| {
        let height = f32::from(rows) / f32::from(keys);
        (0..keys).map(move |key| (f32::from(start) + f32::from(key) * height, height))
    });
    let (floor, ceiling) = (f32::from(lowest), f32::from(TOP + 1));
    let seen = keys.filter(move |(start, height)| *start < ceiling && start + height > floor);
    seen.map(move |(start, height)| {
        let row = row_height();
        ((ceiling - start - height) * row, height * row)
    })
}

/// Клавиатура: белые клавиши, чёрные поверх них и линии между белыми.
#[component]
fn Piano() -> Element {
    let is_drawn = use_memo(|| editor().is_own(WHITE_KEY));
    let row = row_height();
    let sharps: Vec<u8> = pitches().filter(|pitch| is_sharp(*pitch)).collect();
    // Между двумя белыми клавишами без чёрной линия идёт во всю ширину.
    let whole = pitches().filter(|pitch| !is_sharp(*pitch) && *pitch > TOP - ROWS + 1);
    let whole = whole.filter(|pitch| !is_sharp(pitch - 1));
    rsx! {
        Spot {
            of: "midi_pkey1",
            class: "piano",
            // Рисунок ложится на каждую клавишу отдельно, а не на всё поле.
            picture: (!is_drawn()).then_some(WHITE_KEY),
            if is_drawn() {
                for (index , (top , height)) in white_keys().enumerate() {
                    Spot {
                        key: "{index}",
                        of: "midi_pkey1",
                        class: "white-key",
                        picture: WHITE_KEY,
                        place: "top:{top}%;height:{height}%",
                    }
                }
            } else {
                for pitch in sharps.iter().copied() {
                    Spot {
                        key: "{pitch}",
                        of: "midi_pkey3",
                        class: "key-line",
                        place: "top:{top(pitch) + row / 2.0}%;left:{BLACK_KEY}%",
                    }
                }
                for pitch in whole {
                    Spot {
                        key: "{pitch}",
                        of: "midi_pkey3",
                        class: "key-line",
                        place: "top:{top(pitch) + row}%;left:0",
                    }
                }
            }
            for pitch in sharps {
                Spot {
                    key: "{pitch}",
                    of: "midi_pkey2",
                    class: "black-key",
                    picture: "piano_black_key",
                    place: "top:{top(pitch)}%;height:{row}%;width:{BLACK_KEY}%",
                }
            }
            Spot {
                of: "midi_pkey2",
                class: "key-name",
                ink: true,
                place: "top:{top(MIDDLE_C)}%;height:{row}%",
                "C4"
            }
        }
    }
}

/// Линейка: такты крупно, доли мелко.
#[component]
fn Ruler() -> Element {
    let beats = (0..BARS * BEATS).map(|beat| {
        let (bar, part) = (FIRST_BAR + beat / BEATS, beat % BEATS);
        let place = left(f32::from(beat * STEPS_IN_BEAT));
        let name = match part {
            0 => bar.to_string(),
            part => format!("{bar}.{}", part + 1),
        };
        (place, part == 0, name)
    });
    rsx! {
        Spot { of: "midi_rulerbg", class: "roll-ruler",
            for (place , is_bar , name) in beats {
                Spot {
                    key: "{name}",
                    of: "midi_rulerfg",
                    class: if is_bar { "beat bar" } else { "beat" },
                    ink: true,
                    place: "left:{place}%",
                    {name}
                }
            }
            Spot {
                of: "midi_selbg",
                class: "loop",
                place: "left:{left(SELECTION.0)}%;width:{left(SELECTION.1) - left(SELECTION.0)}%",
            }
            Spot { of: "midi_editcurs", class: "head", ink: true, place: "left:{left(CURSOR)}%" }
        }
    }
}

/// Ряды клавиш, сетка, ноты, выделение и курсор.
#[component]
fn Roll() -> Element {
    let row = row_height();
    let rows = pitches().map(|pitch| {
        let (inside, outside) = match (is_sharp(pitch), is_chosen(pitch)) {
            (false, false) => ("midi_trackbg1", "midi_trackbg_outer1"),
            (true, false) => ("midi_trackbg2", "midi_trackbg_outer2"),
            (false, true) => ("midi_selpitch1", "midi_trackbg_outer1"),
            (true, true) => ("midi_selpitch2", "midi_trackbg_outer2"),
        };
        (pitch, inside, outside)
    });
    let lines = (0..STEPS).map(|step| {
        let key = match step {
            step if step % (BEATS * STEPS_IN_BEAT) == 0 => "midi_grid2",
            step if step % STEPS_IN_BEAT == 0 => "midi_grid3",
            _ => "midi_grid1",
        };
        (step, key)
    });
    rsx! {
        div { class: "roll",
            for (pitch , inside , outside) in rows {
                Spot { key: "{pitch}", of: inside, class: "pitch",
                    Spot { of: outside, class: "outside", place: "width:{OUTSIDE}%" }
                }
            }
            Spot { of: "midioct", class: "octave", place: "top:{top(MIDDLE_C) + row}%" }
            for (step , key) in lines {
                Spot {
                    key: "{step}",
                    of: key,
                    class: "grid",
                    place: "left:{left(f32::from(step))}%",
                }
            }
            Spot {
                of: "midi_selbg",
                class: "time-selection",
                place: "left:{left(SELECTION.0)}%;width:{left(SELECTION.1) - left(SELECTION.0)}%",
            }
            for note in &NOTES {
                Spot {
                    key: "{note.start}",
                    of: note.state.key(),
                    class: "note",
                    place: "top:{top(note.pitch)}%;height:{row}%;left:{left(f32::from(note.start))}%;width:{left(f32::from(note.length)) - left(0.0)}%",
                }
            }
            Spot { of: "midi_editcurs", class: "cursor", place: "left:{left(CURSOR)}%" }
        }
    }
}

/// Дорожка Velocity: по столбику на ноту.
#[component]
fn Velocities() -> Element {
    rsx! {
        Spot { of: "midi_rulerbg", class: "cc",
            Spot { of: "midi_trackbg_outer2", class: "edge above" }
            Spot { of: "midi_trackbg_outer2", class: "edge below" }
            Spot { of: "midi_gridh", class: "center" }
            for note in &NOTES {
                Spot {
                    key: "{note.start}",
                    of: note.state.key(),
                    class: "velocity",
                    place: "left:{left(f32::from(note.start))}%;height:{note.velocity}%",
                }
            }
            Spot {
                of: "midi_selbg",
                class: "time-selection",
                place: "left:{left(SELECTION.0)}%;width:{left(SELECTION.1) - left(SELECTION.0)}%",
            }
            Spot { of: "midi_editcurs", class: "cursor", place: "left:{left(CURSOR)}%" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_white_keys_cover_the_keyboard() {
        let mut keys: Vec<_> = white_keys().collect();
        keys.sort_by(|one, other| one.0.total_cmp(&other.0));
        assert!(keys[0].0 <= 0.01);
        for pair in keys.windows(2) {
            let gap = pair[1].0 - pair[0].0 - pair[0].1;
            assert!(gap.abs() < 0.01, "{gap}");
        }
        let (start, height) = keys[keys.len() - 1];
        assert!(start + height >= 99.99);
        // Граница октавы — там же, где у рядов нот: под нотой до.
        let edge = top(MIDDLE_C) + row_height();
        assert!(
            keys.iter()
                .any(|(start, height)| (start + height - edge).abs() < 0.01)
        );
    }

    #[test]
    fn rows_follow_the_keyboard() {
        let sharps: Vec<u8> = pitches().filter(|pitch| is_sharp(*pitch)).collect();
        // От соль первой октавы вниз: фа-диез, ре-диез, до-диез, ля-диез…
        assert_eq!(sharps, [66, 63, 61, 58, 56, 54]);
        assert_eq!(top(TOP), 0.0);
        assert!((top(TOP - ROWS + 1) + row_height() - 100.0).abs() < 0.01);
    }

    #[test]
    fn notes_stay_on_the_screen() {
        for note in &NOTES {
            assert!(
                note.pitch <= TOP && note.pitch > TOP - ROWS,
                "нота {}",
                note.pitch
            );
            assert!(note.start + note.length <= STEPS, "нота {}", note.start);
        }
        assert_eq!(left(0.0), OUTSIDE);
        assert_eq!(left(f32::from(STEPS)), 100.0);
    }

    #[test]
    fn rows_of_selected_notes_are_highlighted() {
        let chosen: Vec<u8> = pitches().filter(|pitch| is_chosen(*pitch)).collect();
        // И белая, и чёрная клавиша: у каждой свой цвет подсветки.
        assert_eq!(chosen, [62, 61]);
    }
}
