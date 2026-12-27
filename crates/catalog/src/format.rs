//! Устройство картинки: как REAPER делит её на кадры и растягивает.

use crate::{Image, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    /// Три кадра в ряд: обычный, под указателем, нажатый.
    Button,
    /// Те же три кадра друг под другом: строка списка.
    Row,
    /// Жёлоб фейдера: концы не растягиваются.
    Groove(Axis),
    /// Движок фейдера: рисуется в своём размере.
    Thumb(Axis),
    /// Лента поворотов ручки.
    Knob,
    /// Полосы погасшего и горящего индикатора.
    Strip(Axis),
    /// Перегрузка: погасшая и горящая половины.
    Clip(Axis),
    /// Фон панели, поля, имени или списка.
    Backdrop,
    /// Клип в аранжировке: картинка поверх его цвета.
    Item,
    /// Одноцветный фон индикатора.
    Well,
    /// Рисунок поверх индикатора: REAPER растягивает его на весь индикатор.
    Overlay,
    /// Полосы, ползунки и кнопки прокрутки на одной карте.
    Scrollbar,
}

/// Поле темпа REAPER рисует кнопкой, хотя в раскладке это текст.
const TEXT_BUTTON: &str = "transport_bpm";

impl Image {
    /// Устройство картинки у элемента этого вида. `None` — рисовать её не нужно:
    /// без неё REAPER обходится.
    pub fn format(&self, kind: Kind) -> Option<Format> {
        let axis = match self.state.ends_with("-vertical") {
            true => Axis::Vertical,
            false => Axis::Horizontal,
        };
        let part = self.state.strip_suffix("-vertical").unwrap_or(self.state);
        let format = match (kind, part) {
            (Kind::Button, _) => Format::Button,
            (Kind::Fader, "track") => Format::Groove(axis),
            (Kind::Fader, "thumb") => Format::Thumb(axis),
            (Kind::Fader, "knob") => Format::Knob,
            (Kind::TrackMeter | Kind::MasterMeter | Kind::MasterMixerMeter, part) => match part {
                "strip" => Format::Strip(axis),
                "clip" => Format::Clip(axis),
                "background" => Format::Well,
                "overlay" => Format::Overlay,
                _ => return None,
            },
            (Kind::List | Kind::ParameterList | Kind::InnerList, part) => match part {
                "background" => Format::Backdrop,
                "knob" if self.name.ends_with("_stack") => Format::Knob,
                "knob" | "meter" => return None,
                _ => Format::Row,
            },
            _ if self.name == TEXT_BUTTON => Format::Button,
            _ => Format::Backdrop,
        };
        Some(format)
    }
}
