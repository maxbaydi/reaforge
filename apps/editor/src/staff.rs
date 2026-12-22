//! Нотный стан в цифрах: где на листе стоят линейки, ноты и паузы примера.

use crate::midi::{BARS, BEATS, MIDDLE_C, NOTES, Note, STEPS, STEPS_IN_BEAT};

/// Лист в своих единицах: в них заданы и ноты, и всё, что лежит поверх них.
pub const WIDTH: f32 = 360.0;
pub const HEIGHT: f32 = 128.0;
/// Расстояние между линейками стана и их число.
pub const SPACE: f32 = 6.0;
pub const LINES: u8 = 5;
/// Левый край станов, начало первого такта и конец последнего.
pub const LEFT: f32 = 12.0;
pub const START: f32 = 62.0;
pub const END: f32 = 352.0;
/// Где стоят ключ и размер такта.
pub const CLEF: f32 = 16.0;
pub const METER: f32 = 44.0;
/// Головка ноты стоит чуть правее начала своей доли.
pub const HEAD_SHIFT: f32 = 8.0;
/// Полуоси головки ноты.
pub const HEAD: (f32, f32) = (3.6, 2.6);
pub const STEM: f32 = 3.5 * SPACE;
/// Половина ширины добавочной линейки.
pub const LEDGER: f32 = 6.0;
/// Верх флажков петли и курсора.
pub const FLAG_TOP: f32 = 10.0;
pub const CURSOR_TOP: f32 = 15.0;

pub const STEPS_IN_BAR: u8 = BEATS * STEPS_IN_BEAT;
pub const HALF_BAR: u8 = BEATS / 2;
/// Ступени звукоряда для двенадцати полутонов: диез стоит на ступени своей ноты.
pub const DEGREES: [i8; 12] = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];
pub const DEGREES_IN_OCTAVE: i8 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Staff {
    Treble,
    Bass,
}

impl Staff {
    pub const ALL: [Self; 2] = [Self::Treble, Self::Bass];

    /// Ноты от до первой октавы и выше пишутся в скрипичном ключе.
    pub fn of(pitch: u8) -> Self {
        match degree(pitch) {
            0.. => Self::Treble,
            _ => Self::Bass,
        }
    }

    /// Верхняя линейка.
    pub fn top(self) -> f32 {
        match self {
            Self::Treble => 30.0,
            Self::Bass => 84.0,
        }
    }

    /// Ступень на верхней линейке: фа второй октавы и ля малой.
    pub fn top_degree(self) -> i8 {
        match self {
            Self::Treble => 10,
            Self::Bass => -2,
        }
    }

    pub fn bottom(self) -> f32 {
        self.top() + f32::from(LINES - 1) * SPACE
    }

    pub fn middle(self) -> f32 {
        (self.top() + self.bottom()) / 2.0
    }

    /// Высота ступени на этом стане.
    pub fn height(self, degree: i8) -> f32 {
        self.top() + f32::from(self.top_degree() - degree) * SPACE / 2.0
    }
}

/// Ступень ноты, считая от до первой октавы.
pub fn degree(pitch: u8) -> i8 {
    let octave = (pitch / 12) as i8 - (MIDDLE_C / 12) as i8;
    octave * DEGREES_IN_OCTAVE + DEGREES[usize::from(pitch % 12)]
}

/// Место восьмой на листе.
pub fn across(step: f32) -> f32 {
    START + step * (END - START) / f32::from(STEPS)
}

/// Середина головки ноты.
pub fn head(note: &Note) -> (f32, f32) {
    let staff = Staff::of(note.pitch);
    let x = across(f32::from(note.start)) + HEAD_SHIFT;
    (x, staff.height(degree(note.pitch)))
}

/// Доли листа в процентах: по ним стоит то, что лежит поверх нот.
pub fn wide(x: f32) -> f32 {
    x / WIDTH * 100.0
}

pub fn tall(y: f32) -> f32 {
    y / HEIGHT * 100.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Whole,
    Half,
    Quarter,
}

/// Паузы стана в такте и доли, с которых они начинаются. Пустой такт — целая пауза,
/// пустая половина такта — половинная.
pub fn rests(staff: Staff, bar: u8) -> Vec<(u8, Rest)> {
    let is_silent = |beat: u8| {
        let step = bar * STEPS_IN_BAR + beat * STEPS_IN_BEAT;
        let mut notes = NOTES.iter().filter(|note| Staff::of(note.pitch) == staff);
        !notes.any(|note| note.start <= step && step < note.start + note.length)
    };
    if (0..BEATS).all(is_silent) {
        return vec![(0, Rest::Whole)];
    }
    let mut rests = Vec::new();
    for half in [0, HALF_BAR] {
        let silent: Vec<u8> = (half..half + HALF_BAR)
            .filter(|beat| is_silent(*beat))
            .collect();
        match silent.len() == usize::from(HALF_BAR) {
            true => rests.push((half, Rest::Half)),
            false => rests.extend(silent.into_iter().map(|beat| (beat, Rest::Quarter))),
        }
    }
    rests
}

/// Все паузы листа: стан, такт, доля и вид.
pub fn all_rests() -> Vec<(Staff, u8, u8, Rest)> {
    let places = Staff::ALL
        .into_iter()
        .flat_map(|staff| (0..BARS).map(move |bar| (staff, bar)));
    let rests = places.flat_map(|(staff, bar)| {
        let rests = rests(staff, bar).into_iter();
        rests.map(move |(beat, rest)| (staff, bar, beat, rest))
    });
    rests.collect()
}

/// Ключ и размер такта помещаются перед первым тактом.
const _: () = assert!(CLEF > LEFT && METER < START);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pitch_stands_on_its_degree() {
        let degrees = [
            (60, 0),
            (61, 0),
            (62, 1),
            (64, 2),
            (66, 3),
            (67, 4),
            (72, 7),
        ];
        for (pitch, expected) in degrees
            .into_iter()
            .chain([(59, -1), (57, -2), (55, -3), (48, -7)])
        {
            assert_eq!(degree(pitch), expected, "нота {pitch}");
        }
        assert_eq!(
            Staff::of(60),
            Staff::Treble,
            "до первой октавы — в скрипичном ключе"
        );
        assert_eq!(Staff::of(59), Staff::Bass);
    }

    #[test]
    fn lines_and_spaces_follow_the_clefs() {
        let (treble, bass) = (Staff::Treble, Staff::Bass);
        // Соль первой октавы — на второй линейке снизу, ми — на нижней.
        assert_eq!(treble.height(degree(67)), treble.bottom() - SPACE);
        assert_eq!(treble.height(degree(64)), treble.bottom());
        // До первой октавы — на добавочной линейке под станом.
        assert_eq!(treble.height(0), treble.bottom() + SPACE);
        // Ля малой октавы — на верхней линейке басового стана, фа — на второй.
        assert_eq!(bass.height(degree(57)), bass.top());
        assert_eq!(bass.height(degree(53)), bass.top() + SPACE);
        assert!(
            treble.height(0) < bass.top(),
            "станы не наезжают друг на друга"
        );
    }

    #[test]
    fn silent_beats_are_filled_with_rests() {
        use Rest::{Half, Quarter, Whole};
        // Первый такт: три ноты в басу, четвёртая — до-диез — в скрипичном ключе.
        assert_eq!(rests(Staff::Treble, 0), [(0, Half), (2, Quarter)]);
        assert_eq!(rests(Staff::Bass, 0), [(3, Quarter)]);
        // Второй такт целиком в скрипичном ключе.
        assert_eq!(rests(Staff::Treble, 1), []);
        assert_eq!(rests(Staff::Bass, 1), [(0, Whole)]);
        assert_eq!(rests(Staff::Treble, 2), [(2, Half)]);
        assert_eq!(rests(Staff::Bass, 2), [(0, Half)]);
        assert_eq!(all_rests().len(), 6);
    }

    #[test]
    fn everything_stays_on_the_sheet() {
        for note in &NOTES {
            let (x, y) = head(note);
            assert!(
                x - LEDGER * 2.0 > START - HEAD_SHIFT && x + HEAD.0 < END,
                "нота {}",
                note.start
            );
            assert!(
                y - STEM > FLAG_TOP && y + STEM < HEIGHT,
                "нота {}",
                note.start
            );
            // Добавочная линейка примеру нужна только для до первой октавы: остальные
            // ноты стоят на стане или вплотную к его крайним линейкам.
            let staff = Staff::of(note.pitch);
            let near = SPACE / 2.0;
            let is_on_staff = (staff.top() - near..=staff.bottom() + near).contains(&y);
            assert!(
                is_on_staff || degree(note.pitch) == 0,
                "нота {}",
                note.pitch
            );
        }
        assert_eq!(across(0.0), START);
        assert_eq!(across(f32::from(STEPS)), END);
    }
}
