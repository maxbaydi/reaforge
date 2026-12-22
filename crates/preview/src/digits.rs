//! Цифры на шкале индикатора — там же, где их рисует REAPER.
//!
//! Места, шаг и пороги сняты со снимков REAPER 7.84. Размер букв от масштаба
//! экрана не зависит, поэтому на 150 % цифры есть и там, где на 100 % их нет.

use catalog::Kind;
use walter::Area;

use crate::Rgba;

/// Уже этого REAPER цифр не рисует. У мастера в микшере они есть всегда.
const MIN_WIDTH: f32 = 13.0;
/// Цвета шкалы, если тема их не задала.
const TOP: Rgba = [255, 255, 255, 255];
const BOTTOM: Rgba = [100, 100, 100, 255];

/// Сколько децибел помещается на шкале.
const RANGE: f32 = 68.0;
/// Верх шкалы пиков и верх шкалы RMS, дБ.
const PEAK_TOP: f32 = 6.0;
const RMS_TOP: f32 = 20.0;
const PEAKS: [i32; 5] = [-6, -18, -30, -42, -54];
const LEVELS: [i32; 10] = [12, 6, 0, -6, -12, -18, -24, -30, -36, -42];

/// Выше этого стоит значение пика.
const READOUT: f32 = 14.0;
/// Половина высоты цифры.
const HALF: f32 = 4.0;
/// Ближе друг к другу цифры не ставятся.
const STEP: f32 = 9.0;
/// Строка RMS под шкалой мастера.
pub(crate) const RMS_ROW: f32 = 12.0;

/// Цвет цифр сверху и снизу. `None` — их не видно.
pub(crate) fn inks(kind: Kind, area: Area, own: [Option<Rgba>; 2]) -> Option<[Rgba; 2]> {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    let is_wide = match kind {
        Kind::MasterMixerMeter => true,
        // Лежачий индикатор не проверен: чего не знаем, того не показываем.
        Kind::TrackMeter | Kind::MasterMeter => width >= MIN_WIDTH && height > width,
        _ => false,
    };
    let inks = [own[0].unwrap_or(TOP), own[1].unwrap_or(BOTTOM)];
    let is_visible = inks.iter().any(|ink| ink[3] > 0);
    (is_wide && is_visible).then_some(inks)
}

/// В каком столбце стоит цифра.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Column {
    Left,
    Middle,
    Right,
}

impl Column {
    pub fn class(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Middle => "middle",
            Self::Right => "right",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mark {
    pub column: Column,
    pub text: String,
    /// Середина цифры от верха индикатора.
    pub middle: f32,
    /// То же долей всей шкалы: от неё зависит яркость.
    pub share: f32,
}

/// Цифры индикатора такой высоты.
pub(crate) fn marks(is_master: bool, height: f32) -> Vec<Mark> {
    let place = |column, top: f32, levels: &[i32]| {
        let mut last = f32::MIN;
        let mut marks = Vec::new();
        for level in levels {
            let share = (top - *level as f32) / RANGE;
            let middle = share * height;
            if middle < READOUT || middle > height - HALF || middle - last < STEP {
                continue;
            }
            last = middle;
            let text = match column {
                Column::Left => level.abs().to_string(),
                Column::Middle => format!("{level}-"),
                Column::Right => level.to_string(),
            };
            marks.push(Mark {
                column,
                text,
                middle,
                share,
            });
        }
        marks
    };
    let mut marks = place(Column::Middle, PEAK_TOP, &PEAKS);
    if is_master {
        marks.extend(place(Column::Left, RMS_TOP, &LEVELS));
        marks.extend(place(Column::Right, RMS_TOP, &LEVELS));
    }
    marks
}

/// Цвет цифры между верхом и низом шкалы.
pub(crate) fn ink([top, bottom]: [Rgba; 2], share: f32) -> Rgba {
    std::array::from_fn(|part| {
        let (from, to) = (f32::from(top[part]), f32::from(bottom[part]));
        (from + (to - from) * share).round() as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(marks: &[Mark], column: Column) -> Vec<&str> {
        let own = marks.iter().filter(|mark| mark.column == column);
        own.map(|mark| mark.text.as_str()).collect()
    }

    #[test]
    fn numbers_stand_where_reaper_puts_them() {
        let marks = marks(false, 133.0);
        let all = ["-6-", "-18-", "-30-", "-42-", "-54-"];
        assert_eq!(texts(&marks, Column::Middle), all);
        // Середины цифр на снимке полосы высотой 133.
        for (mark, seen) in marks.iter().zip([23.0, 46.5, 70.0, 93.5, 117.0]) {
            assert!((mark.middle - seen).abs() < 1.5, "{mark:?}, а не {seen}");
        }
    }

    #[test]
    fn a_low_meter_drops_what_does_not_fit() {
        let low = marks(false, 73.0);
        assert_eq!(
            texts(&low, Column::Middle),
            ["-18-", "-30-", "-42-", "-54-"]
        );
        assert_eq!(marks(false, 12.0), []);
        let tight = marks(false, 40.0);
        let mut pairs = tight.windows(2);
        assert!(pairs.all(|pair| pair[1].middle - pair[0].middle >= STEP));
    }

    #[test]
    fn the_master_has_two_more_columns() {
        let marks = marks(true, 132.0);
        let right = [
            "12", "6", "0", "-6", "-12", "-18", "-24", "-30", "-36", "-42",
        ];
        assert_eq!(texts(&marks, Column::Right), right);
        assert_eq!(texts(&marks, Column::Left)[4], "12", "слева без минуса");
    }

    #[test]
    fn numbers_fade_to_the_bottom() {
        let bright = ink([TOP, BOTTOM], 0.18)[0];
        let dim = ink([TOP, BOTTOM], 0.88)[0];
        // На снимке 240 у «−6» и 120 у «−54».
        assert!(
            bright.abs_diff(240) < 16 && dim.abs_diff(120) < 8,
            "{bright} {dim}"
        );
    }
}
