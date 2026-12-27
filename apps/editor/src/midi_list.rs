//! Список событий MIDI на холсте: те же ноты, что в редакторе, строками. Какой цвет
//! темы красит какую его часть, снято с REAPER 7.84 так же, как для редактора.

use dioxus::prelude::*;

use crate::midi::{BEATS, FIRST_BAR, MIDDLE_C, NOTES, Note, STEPS_IN_BEAT, State};
use crate::spot::Spot;

/// Столбцы списка и их ширина в процентах.
const COLUMNS: [(&str, f32); 7] = [
    ("Index", 10.0),
    ("Position", 15.0),
    ("Length", 14.0),
    ("Channel", 17.0),
    ("Type", 12.0),
    ("Parameter", 18.0),
    ("Value", 14.0),
];
const STEPS_IN_BAR: u8 = BEATS * STEPS_IN_BEAT;
/// Сотых доли в одной восьмой: время REAPER пишет как «такт.доля.сотые».
const HUNDREDTHS: u8 = 100 / STEPS_IN_BEAT;
const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// Октава ноты до, которую REAPER называет C4.
const MIDDLE_OCTAVE: i16 = 4;
/// Сила нажатия в примере задана в процентах, а в MIDI — до 127.
const FULL_VELOCITY: f32 = 127.0;
/// Канал, в котором лежат все ноты примера.
const CHANNEL: u8 = 1;

/// Доля и сотые внутри такта.
fn inside_bar(steps: u8) -> (u8, u8) {
    let rest = steps % STEPS_IN_BAR;
    (rest / STEPS_IN_BEAT, rest % STEPS_IN_BEAT * HUNDREDTHS)
}

/// Место события: такты и доли считаются с единицы.
fn position(start: u8) -> String {
    let (beat, hundredths) = inside_bar(start);
    let bar = FIRST_BAR + start / STEPS_IN_BAR;
    format!("{bar}.{}.{hundredths:02}", beat + 1)
}

/// Длина ноты: целые такты, доли и сотые.
fn length(steps: u8) -> String {
    let (beats, hundredths) = inside_bar(steps);
    format!("{}.{beats}.{hundredths:02}", steps / STEPS_IN_BAR)
}

fn pitch_name(pitch: u8) -> String {
    let octave = i16::from(pitch / 12) - i16::from(MIDDLE_C / 12) + MIDDLE_OCTAVE;
    format!("{}{octave}", NAMES[usize::from(pitch % 12)])
}

fn velocity(percent: u8) -> u8 {
    (f32::from(percent) * FULL_VELOCITY / 100.0).round() as u8
}

/// Строка события. Первую REAPER помечает как текущую.
fn cells(index: usize, note: &Note) -> [String; COLUMNS.len()] {
    let mark = if index == 0 { " <<" } else { "" };
    let muted = if note.state == State::Muted {
        " MUTED"
    } else {
        ""
    };
    [
        format!("{}{mark}", index + 1),
        position(note.start),
        length(note.length),
        format!("{CHANNEL}{muted}"),
        "Note".to_owned(),
        pitch_name(note.pitch),
        velocity(note.velocity).to_string(),
    ]
}

/// Правые края столбцов, кроме последнего: по ним идут линии.
fn edges() -> Vec<f32> {
    let widths = COLUMNS.iter().map(|(_, width)| *width);
    let edges = widths.scan(0.0, |edge, width| {
        *edge += width;
        Some(*edge)
    });
    edges.take(COLUMNS.len() - 1).collect()
}

#[component]
pub fn MidiList() -> Element {
    rsx! {
        div { class: "midi-list",
            // Шапку рисует система: от темы она не зависит.
            div { class: "titles",
                for (name , width) in COLUMNS {
                    span { key: "{name}", style: "width:{width}%", {name} }
                }
            }
            Spot { of: "midieditorlist_bg", class: "events",
                for index in 0..NOTES.len() {
                    Event { key: "{index}", index }
                }
                for edge in edges() {
                    Spot {
                        key: "{edge}",
                        of: "midieditorlist_grid",
                        class: "column-line",
                        place: "left:{edge}%",
                    }
                }
            }
        }
    }
}

/// Строка события и линия под ней.
#[component]
fn Event(index: usize) -> Element {
    let note = &NOTES[index];
    let (back, ink) = match note.state {
        State::Selected => ("midieditorlist_selbg", "midieditorlist_selfg"),
        State::Plain | State::Muted => ("midieditorlist_bg", "midieditorlist_fg"),
    };
    let cells = COLUMNS.iter().zip(cells(index, note));
    rsx! {
        Spot { of: back, class: if index == 0 { "event current" } else { "event" },
            for ((name , width) , text) in cells {
                div { key: "{name}", class: "cell", style: "width:{width}%",
                    Spot { of: ink, class: "word", ink: true, {text} }
                }
            }
        }
        Spot { of: "midieditorlist_grid", class: "rule" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_written_in_bars_beats_and_hundredths() {
        let places = [
            (0, "2.1.00"),
            (3, "2.2.50"),
            (6, "2.4.00"),
            (8, "3.1.00"),
            (23, "4.4.50"),
        ];
        for (start, text) in places {
            assert_eq!(position(start), text, "восьмая {start}");
        }
        for (steps, text) in [(1, "0.0.50"), (2, "0.1.00"), (8, "1.0.00"), (11, "1.1.50")] {
            assert_eq!(length(steps), text, "длина {steps}");
        }
    }

    #[test]
    fn notes_are_named_from_middle_c() {
        let names = [
            (60, "C4"),
            (61, "C#4"),
            (55, "G3"),
            (67, "G4"),
            (72, "C5"),
            (47, "B2"),
        ];
        for (pitch, name) in names {
            assert_eq!(pitch_name(pitch), name);
        }
        assert_eq!(
            (velocity(100), velocity(72), velocity(50), velocity(0)),
            (127, 91, 64, 0)
        );
    }

    #[test]
    fn a_row_tells_what_the_editor_shows() {
        assert_eq!(
            cells(0, &NOTES[0]),
            ["1 <<", "2.1.00", "0.1.00", "1", "Note", "G3", "91"]
        );
        let muted = NOTES.iter().position(|note| note.state == State::Muted);
        let muted = muted.unwrap();
        assert_eq!(cells(muted, &NOTES[muted])[3], "1 MUTED");
        assert_eq!(cells(muted, &NOTES[muted])[0], (muted + 1).to_string());
    }

    #[test]
    fn columns_fill_the_list() {
        let total: f32 = COLUMNS.iter().map(|(_, width)| width).sum();
        assert_eq!(total, 100.0);
        let edges = edges();
        assert_eq!(edges.len(), COLUMNS.len() - 1);
        assert_eq!((edges[0], edges[5]), (10.0, 86.0));
    }
}
