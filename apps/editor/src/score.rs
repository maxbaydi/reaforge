//! Нотный стан на холсте: ноты редактора MIDI, записанные нотами. Что чем красится,
//! снято с REAPER 7.84: лист, ноты с линейками, выделение времени и флажки петли —
//! своими цветами, полоски длины у выбранных нот — цветом выбранной ноты редактора,
//! линия курсора — цветом курсора аранжировки, его головка — цветом курсора MIDI.

use dioxus::prelude::*;

use crate::midi::{
    BARS, BEATS, CURSOR, FIRST_BAR, NOTES, SELECTION, STEPS, STEPS_IN_BEAT, State, is_sharp,
};
use crate::mock::Spot;
use crate::staff::{
    CLEF, CURSOR_TOP, END, FLAG_TOP, HALF_BAR, HEAD, HEAD_SHIFT, HEIGHT, LEDGER, LEFT, LINES,
    METER, Rest, SPACE, STEM, STEPS_IN_BAR, Staff, WIDTH, across, all_rests, degree, head, tall,
    wide,
};

/// Ключи нарисованы для стана с таким расстоянием между линейками.
const CLEF_SPACE: f32 = 8.0;
const TREBLE_CLEF: &str = "M6.5 40.5C6.5 44.5 12 45 12 40L9.5 0C9-6 12-11 14-10.5C16.5-9.5 16-2 11 5\
    C6 11 2 15 2 22C2 29 7 33.5 12 33C17 32.5 19.5 28 18.5 24C17.5 19.5 12 18 9 21\
    C6.5 23.5 7 28 10.5 28.5";
const BASS_CLEF: &str = "M4.5 9C3 3 8-1 13 .5C18.5 2.5 18.5 11 14.5 17C11.5 21.5 6.5 25.5 2 27.5";
/// Точки ключей: середина и радиус.
const TREBLE_DOTS: [(f32, f32, f32); 1] = [(7.6, 40.2, 1.9)];
const BASS_DOTS: [(f32, f32, f32); 3] = [(5.0, 8.5, 2.4), (22.5, 4.0, 1.5), (22.5, 12.0, 1.5)];
/// Наклон головки ноты в градусах.
const HEAD_TILT: f32 = -20.0;
/// Половина ширины паузы.
const REST: f32 = 3.2;
/// Высота номеров тактов.
const NUMBERS: f32 = 22.0;

/// Рисунок ключа стана и его точки.
fn clef(staff: Staff) -> (&'static str, &'static [(f32, f32, f32)]) {
    match staff {
        Staff::Treble => (TREBLE_CLEF, &TREBLE_DOTS),
        Staff::Bass => (BASS_CLEF, &BASS_DOTS),
    }
}

#[component]
pub fn MidiScore() -> Element {
    let (from, to) = (across(SELECTION.0), across(SELECTION.1));
    let (top, bottom) = (Staff::Treble.top(), Staff::Bass.bottom());
    let staves = format!("top:{}%;height:{}%", tall(top), tall(bottom - top));
    let steps = (1..STEPS).filter(|step| step % STEPS_IN_BAR != 0);
    // Внутри выделения REAPER рисует сетку светлой, цветом листа.
    let steps = steps.map(|step| {
        let at = f32::from(step);
        let is_inside = SELECTION.0 < at && at < SELECTION.1;
        (at, if is_inside { "score_bg" } else { "score_fg" })
    });
    let chosen = NOTES.iter().filter(|note| note.state == State::Selected);
    let lengths = chosen.map(|note| {
        let (x, y) = head(note);
        let width = across(f32::from(note.length)) - across(0.0);
        (x - HEAD.0, y - HEAD.1, width)
    });
    rsx! {
        Spot { of: "score_bg", class: "midi-score",
            div { class: "sheet", style: "aspect-ratio:{WIDTH}/{HEIGHT}",
                Spot {
                    of: "score_timesel",
                    class: "selection",
                    place: "left:{wide(from)}%;width:{wide(to - from)}%;{staves}",
                }
                for (at , key) in steps {
                    Spot {
                        key: "{at}",
                        of: key,
                        class: "step",
                        place: "left:{wide(across(at))}%;{staves}",
                    }
                }
                for (x , y , width) in lengths {
                    Spot {
                        key: "{x}",
                        of: "midi_notefg",
                        class: "length",
                        place: "left:{wide(x)}%;width:{wide(width)}%;top:{tall(y)}%;height:{tall(HEAD.1 * 2.0)}%",
                    }
                }
                Spot { of: "score_fg", class: "notation", ink: true, Notation {} }
                for (edge , class) in [(from, "flag"), (to, "flag end")] {
                    Spot {
                        key: "{class}",
                        of: "score_loop",
                        class,
                        ink: true,
                        place: "left:{wide(edge)}%;top:{tall(FLAG_TOP)}%;height:{tall(top - FLAG_TOP)}%",
                    }
                }
                Spot {
                    of: "col_cursor",
                    class: "caret",
                    place: "left:{wide(across(CURSOR))}%;top:{tall(CURSOR_TOP)}%;height:{tall(bottom - CURSOR_TOP)}%",
                }
                Spot {
                    of: "midi_editcurs",
                    class: "head",
                    ink: true,
                    place: "left:{wide(across(CURSOR))}%;top:{tall(CURSOR_TOP)}%",
                }
            }
        }
    }
}

/// Станы, ключи, размер, такты, ноты и паузы одним рисунком.
#[component]
fn Notation() -> Element {
    let (top, bottom) = (Staff::Treble.top(), Staff::Bass.bottom());
    let lines = Staff::ALL.into_iter().flat_map(|staff| {
        let lines = (0..LINES).map(move |line| staff.top() + f32::from(line) * SPACE);
        lines.map(move |y| (staff, y))
    });
    let bars = (1..=BARS).map(|bar| across(f32::from(bar * STEPS_IN_BAR)));
    let numbers = (0..BARS).map(|bar| (across(f32::from(bar * STEPS_IN_BAR)), FIRST_BAR + bar));
    let (middle, bend) = ((top + bottom) / 2.0, (bottom - top) / 5.0);
    let brace = format!(
        "M{} {top}C{} {} {} {} {} {middle}C{} {} {} {} {} {bottom}",
        LEFT - 2.0,
        LEFT - 8.0,
        top + bend,
        LEFT - 1.0,
        middle - bend / 2.0,
        LEFT - 8.0,
        LEFT - 1.0,
        middle + bend / 2.0,
        LEFT - 8.0,
        bottom - bend,
        LEFT - 2.0,
    );
    rsx! {
        svg { view_box: "0 0 {WIDTH} {HEIGHT}",
            for (staff , y) in lines {
                line {
                    key: "{staff:?}{y}",
                    class: "staff",
                    x1: LEFT,
                    x2: END,
                    y1: y,
                    y2: y,
                }
            }
            path { class: "brace", d: brace }
            line { x1: LEFT, x2: LEFT, y1: top, y2: bottom }
            for x in bars {
                line { key: "{x}", x1: x, x2: x, y1: top, y2: bottom }
            }
            for (x , number) in numbers {
                text { key: "{number}", class: "number", x: x + 2.0, y: NUMBERS, "{number}" }
            }
            for staff in Staff::ALL {
                Signs { key: "{staff:?}", staff }
            }
            for note in &NOTES {
                Sign { key: "{note.start}", start: note.start }
            }
            for (staff , bar , beat , rest) in all_rests() {
                Pause { key: "{staff:?}{bar}{beat}", staff, bar, beat, rest }
            }
        }
    }
}

/// Ключ стана и размер такта.
#[component]
fn Signs(staff: Staff) -> Element {
    let (clef, dots) = clef(staff);
    let scale = SPACE / CLEF_SPACE;
    rsx! {
        g { class: "clef", transform: "translate({CLEF} {staff.top()}) scale({scale})",
            path { d: clef }
            for (x , y , radius) in dots.iter().copied() {
                circle { key: "{y}", cx: x, cy: y, r: radius }
            }
        }
        for half in [HALF_BAR, BEATS] {
            text {
                key: "{half}",
                class: "meter",
                x: METER,
                y: staff.top() + f32::from(half) * SPACE,
                "text-anchor": "middle",
                "{BEATS}"
            }
        }
    }
}

/// Нота: головка, штиль, а где нужно — диез и добавочная линейка.
#[component]
fn Sign(start: u8) -> Element {
    let Some(note) = NOTES.iter().find(|note| note.start == start) else {
        return rsx! {};
    };
    let (x, y) = head(note);
    // В скрипичном ключе штили примера смотрят вверх, в басовом — вниз.
    let (side, end) = match Staff::of(note.pitch) {
        Staff::Treble => (x + HEAD.0 - 0.3, y - STEM),
        Staff::Bass => (x - HEAD.0 + 0.3, y + STEM),
    };
    let sharp = format!(
        "M{} {}v7.6M{} {}v7.6M{} {}l5-1.4M{} {}l5-1.4",
        x - 10.5,
        y - 3.6,
        x - 8.5,
        y - 4.2,
        x - 12.0,
        y - 0.6,
        x - 12.0,
        y + 2.2,
    );
    rsx! {
        if degree(note.pitch) == 0 {
            line { class: "ledger", x1: x - LEDGER, x2: x + LEDGER, y1: y, y2: y }
        }
        if is_sharp(note.pitch) {
            path { class: "sharp", d: sharp }
        }
        ellipse {
            class: "notehead",
            cx: x,
            cy: y,
            rx: HEAD.0,
            ry: HEAD.1,
            transform: "rotate({HEAD_TILT} {x} {y})",
        }
        line { class: "stem", x1: side, x2: side, y1: y, y2: end }
    }
}

/// Пауза: целая висит под второй линейкой, половинная лежит на средней.
#[component]
fn Pause(staff: Staff, bar: u8, beat: u8, rest: Rest) -> Element {
    let begin = across(f32::from(bar * STEPS_IN_BAR));
    let x = match rest {
        Rest::Whole => begin + (across(f32::from(STEPS_IN_BAR)) - across(0.0)) / 2.0,
        Rest::Half | Rest::Quarter => {
            across(f32::from(bar * STEPS_IN_BAR + beat * STEPS_IN_BEAT)) + HEAD_SHIFT
        }
    };
    let middle = staff.middle();
    let block = match rest {
        Rest::Whole => Some(staff.top() + SPACE),
        Rest::Half => Some(middle - SPACE / 2.0),
        Rest::Quarter => None,
    };
    let zigzag = format!(
        "M{} {}L{} {}L{} {}L{} {}C{} {} {} {} {} {}",
        x - 1.5,
        middle - 7.0,
        x + 1.5,
        middle - 3.0,
        x - 1.8,
        middle + 0.5,
        x + 1.5,
        middle + 4.0,
        x - 1.0,
        middle + 2.5,
        x - 3.5,
        middle + 5.0,
        x - 0.5,
        middle + 8.0,
    );
    rsx! {
        match block {
            Some(y) => rsx! {
                rect { class: "rest", x: x - REST, y, width: REST * 2.0, height: SPACE / 2.0 }
            },
            None => rsx! {
                path { class: "rest", d: zigzag }
            },
        }
    }
}
