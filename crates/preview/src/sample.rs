//! Содержимое элементов для показа: названия, значения и строки списков.
//!
//! Надписи такие, какие показывает сам REAPER, поэтому от языка редактора они не
//! зависят.

use catalog::Panel;

/// Трек, который показан: его название и номер.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Who {
    pub name: &'static str,
    pub number: &'static str,
}

impl Default for Who {
    fn default() -> Self {
        Self {
            name: "Vocals",
            number: "3",
        }
    }
}

/// Высота строки списка при 100 %, если тема её не задала.
pub(crate) const ROW_HEIGHT: f32 = 18.0;
/// Размер букв относительно высоты строки.
pub(crate) const ROW_TEXT: f32 = 0.6;

/// Наибольший уровень над шкалой индикатора и строка RMS под ней.
pub(crate) const PEAK: &str = "-6.2";
pub(crate) const RMS: &str = "RMS -18";

/// Сколько списков REAPER показывает в области полосы микшера: эффекты и посылы.
pub(crate) const INNER_LISTS: usize = 2;
/// Сколько строк занято в примере: два эффекта и один посыл.
pub(crate) const USED_ROWS: [usize; 2] = [2, 1];

/// Состояние проигрывателя рядом со временем.
pub(crate) const STATE: &str = "[Stopped]";

/// Строки списка: состояние картинки и надпись.
pub(crate) fn rows(id: &str) -> &'static [(&'static str, &'static str)] {
    match id {
        "fxlist" => &[
            ("on", "ReaEQ"),
            ("bypass", "ReaComp"),
            ("offline", "ReaVerb"),
        ],
        "sendlist" => &[("on", "Reverb"), ("mute", "Delay")],
        "fxparm" => &[("on", "Threshold"), ("bypass", "Frequency")],
        _ => &[],
    }
}

/// Текст, который REAPER показал бы в этом месте.
pub(crate) fn text(panel: Panel, id: &str, who: Who) -> &'static str {
    match id {
        "label" if panel.is_master() => "MASTER",
        "label" if panel == Panel::Envelope => "Volume",
        "label" => who.name,
        "trackidx" => who.number,
        "volume.label" => "-6.2dB",
        "pan.label" => "12%L",
        "width.label" => "100%W",
        "recinput" => "Input 1",
        "infoblock" => "M S",
        "value" => "-3.00dB",
        "status" => "5.1.00 / 0:08.000",
        "sel" => "Selection:  5.1.00  9.1.00  4.0.00",
        "bpm.edit" => "120",
        // На кнопке «настучать темп» REAPER сам рисует ноту со знаком равенства.
        "bpm.tap" => "♩=",
        "curtimesig" => "4/4",
        // Скорость REAPER пишет под своей подписью.
        "rate" => "Rate:\n1.0",
        _ => "",
    }
}

/// Подпись области, которую заполняет сам REAPER.
pub(crate) fn area(id: &str) -> &'static str {
    match id {
        "extmixer.position" => "FX · SENDS",
        "fxembed" => "FX UI",
        "fxlist" => "FX",
        "sendlist" => "SENDS",
        "fxparm" => "PARAMS",
        _ => "",
    }
}
