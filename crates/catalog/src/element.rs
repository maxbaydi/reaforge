//! Элемент панели: вид, доступные свойства и картинки.

use crate::property::Property as P;
use crate::{Panel, Property, panels};

/// Вид элемента определяет, какие свойства у него есть.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Сама панель.
    Frame,
    TrackFrame,
    TransportFrame,
    Button,
    /// Фейдер или ручка.
    Fader,
    Text,
    /// Текст, у которого REAPER не даёт менять отступы.
    PlainText,
    /// Текст, шрифт которого задаётся вне раскладки.
    StatusText,
    /// Список с собственным местом на панели.
    List,
    /// Список параметров эффектов: умеет показывать и чужие строки.
    ParameterList,
    /// Список микшера: место ему выделяет сам REAPER.
    InnerList,
    /// Прямоугольник, который REAPER заполняет сам.
    Area,
    /// Только цвет, без места.
    Tint,
    /// Ряд или колонка: раскладывает элементы, сама не рисуется.
    Group,
    TrackMeter,
    MasterMeter,
    MasterMixerMeter,
}

/// Место значения в WALTER: атрибут и номер в списке координат.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Slot {
    /// `color` в `tcp.label.color`; пусто — координаты самого элемента.
    pub attribute: &'static str,
    pub index: usize,
}

/// Картинка темы и состояние элемента, в котором она видна.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    pub state: &'static str,
    /// Имя файла без расширения.
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Element {
    /// Имя WALTER без панели: `volume.label`. У самой панели пустое.
    pub id: &'static str,
    pub kind: Kind,
    pub images: &'static [Image],
}

/// Начало имён своих элементов темы.
pub const CUSTOM_PREFIX: &str = "custom.";

type Entry = (Property, &'static str, usize);

const PLACE: &[Entry] = &[
    (P::X, "", 0),
    (P::Y, "", 1),
    (P::Width, "", 2),
    (P::Height, "", 3),
    (P::AnchorLeft, "", 4),
    (P::AnchorTop, "", 5),
    (P::AnchorRight, "", 6),
    (P::AnchorBottom, "", 7),
];

const SIZE: &[Entry] = &[(P::Width, "size", 0), (P::Height, "size", 1)];
const MIN_SIZE: &[Entry] = &[(P::MinWidth, "size", 2), (P::MinHeight, "size", 3)];
const TRANSPORT_LIMITS: &[Entry] = &[
    (P::MinWidth, "size.minmax", 0),
    (P::MinHeight, "size.minmax", 1),
    (P::MaxWidth, "size.minmax", 2),
    (P::MaxHeight, "size.minmax", 3),
    (P::DockedHeight, "size.dockedheight", 0),
];
const DROP_INDENTS: &[Entry] = &[
    (P::SiblingIndent, "dragdropinfo", 0),
    (P::ChildIndent, "dragdropinfo", 1),
];

const MARGINS: &[Entry] = &[
    (P::MarginLeft, "margin", 0),
    (P::MarginTop, "margin", 1),
    (P::MarginRight, "margin", 2),
    (P::MarginBottom, "margin", 3),
];
const ALIGN: &[Entry] = &[(P::Align, "margin", 4)];
const FONT: &[Entry] = &[(P::Font, "font", 0)];
const COLOR: &[Entry] = &[(P::Color, "color", 0)];
const BACKGROUND: &[Entry] = &[(P::Background, "color", 4)];

const FADER: &[Entry] = &[
    (P::Pointer, "color", 0),
    (P::ZeroLine, "color", 4),
    (P::Knob, "fadermode", 0),
];

const LIST: &[Entry] = &[
    (P::RowHeight, "font", 1),
    (P::MinColumn, "font", 2),
    (P::MaxColumn, "font", 3),
    (P::LineSpacing, "font", 4),
    (P::ScrollbarGap, "font", 6),
    (P::ScrollbarWidth, "font", 7),
    (P::MarginLeft, "margin", 0),
    (P::MarginRight, "margin", 2),
    (P::ScrollButton, "margin", 5),
    (P::ColumnGap, "margin", 7),
];
const PARAMETER_LIST: &[Entry] = &[
    (P::InstanceAlign, "margin", 6),
    (P::ShowParameters, "visflags", 0),
    (P::ShowEffects, "visflags", 1),
    (P::ShowSends, "visflags", 2),
];

const METER: &[Entry] = &[
    (P::ChannelGap, "vu.div", 0),
    (P::ChannelFit, "vu.div", 1),
    (P::ReductionGap, "vu.div", 2),
    (P::ReductionWidth, "vu.div", 3),
    (P::Readout, "readout.color", 0),
    (P::ReadoutClip, "readout.color", 4),
    (P::RmsReadout, "rmsreadout.color", 0),
    (P::ScaleLitTop, "scale.color.lit.top", 0),
    (P::ScaleLitTopShadow, "scale.color.lit.top", 4),
    (P::ScaleLitBottom, "scale.color.lit.bottom", 0),
    (P::ScaleLitBottomShadow, "scale.color.lit.bottom", 4),
    (P::ScaleUnlitTop, "scale.color.unlit.top", 0),
    (P::ScaleUnlitTopShadow, "scale.color.unlit.top", 4),
    (P::ScaleUnlitBottom, "scale.color.unlit.bottom", 0),
    (P::ScaleUnlitBottomShadow, "scale.color.unlit.bottom", 4),
];
const METER_INPUT: &[Entry] = &[
    (P::InputText, "inputlabel.color", 0),
    (P::InputBox, "inputlabelbox.color", 0),
    (P::InputBorder, "inputlabelbox.color", 4),
];
const METER_RMS: &[Entry] = &[(P::RmsGap, "vu.rmsdiv", 0), (P::RmsSize, "vu.rmsdiv", 1)];

impl Kind {
    fn entries(self) -> &'static [&'static [Entry]] {
        match self {
            Self::Frame => &[SIZE, MIN_SIZE, MARGINS],
            Self::TrackFrame => &[SIZE, MIN_SIZE, MARGINS, DROP_INDENTS],
            Self::TransportFrame => &[SIZE, TRANSPORT_LIMITS, MARGINS],
            Self::Button | Self::Area | Self::Group => &[PLACE],
            Self::Fader => &[PLACE, FADER],
            Self::Text => &[PLACE, COLOR, BACKGROUND, FONT, MARGINS, ALIGN],
            Self::PlainText => &[PLACE, COLOR, BACKGROUND, FONT],
            Self::StatusText => &[PLACE, COLOR, BACKGROUND, MARGINS, ALIGN],
            Self::List => &[PLACE, FONT, ALIGN, LIST],
            Self::ParameterList => &[PLACE, FONT, ALIGN, LIST, PARAMETER_LIST],
            Self::InnerList => &[FONT, ALIGN, LIST],
            Self::Tint => &[COLOR],
            Self::TrackMeter => &[PLACE, METER, METER_INPUT],
            Self::MasterMeter => &[PLACE, METER],
            Self::MasterMixerMeter => &[PLACE, METER, METER_RMS],
        }
    }

    /// Свойства, которые попадают в WALTER, и их места.
    pub fn slots(self) -> impl Iterator<Item = (Property, Slot)> {
        let entries = self.entries().iter().copied().flatten();
        entries.map(|&(property, attribute, index)| (property, Slot { attribute, index }))
    }

    pub fn slot(self, property: Property) -> Option<Slot> {
        let mut slots = self.slots();
        slots.find_map(|(known, slot)| (known == property).then_some(slot))
    }

    /// Есть ли у элемента своё место: такой можно двигать, скрывать и
    /// складывать в группы.
    pub fn is_placed(self) -> bool {
        self.slot(Property::X).is_some()
    }

    pub fn is_meter(self) -> bool {
        matches!(
            self,
            Self::TrackMeter | Self::MasterMeter | Self::MasterMixerMeter
        )
    }

    /// Можно ли задать элементу это свойство.
    pub fn accepts(self, property: Property) -> bool {
        match property {
            // Цифры рядом с индикатором — надписи темы: у них есть шрифт и цвет,
            // хотя сам индикатор в REAPER их не знает.
            Property::Marks | Property::MarksWidth | Property::Font | Property::Color
                if self.is_meter() =>
            {
                true
            }
            Property::Visible | Property::Grow | Property::Stretch => self.is_placed(),
            Property::Gap | Property::CrossAlign => self == Self::Group,
            Property::Align if self == Self::Group => true,
            _ => self.slot(property).is_some(),
        }
    }
}

/// Элементы панели в порядке показа.
pub fn elements(panel: Panel) -> impl Iterator<Item = &'static Element> {
    panels::elements(panel).iter()
}

pub fn element(panel: Panel, id: &str) -> Option<&'static Element> {
    elements(panel).find(|element| element.id == id)
}

/// Сама панель: её размеры, отступы и фон.
pub fn frame(panel: Panel) -> &'static Element {
    panels::frame(panel)
}

/// Вид элемента по имени. Свои элементы (`custom.*`) — тексты и кнопки, которых
/// нет в REAPER: их добавляет сама тема.
pub fn kind(panel: Panel, id: &str) -> Option<Kind> {
    match id.strip_prefix(CUSTOM_PREFIX) {
        Some(_) => Some(Kind::Text),
        None => element(panel, id).map(|element| element.kind),
    }
}

/// Имя картинки своей кнопки: `tcp_custom_go`.
pub fn custom_image(panel: Panel, id: &str) -> String {
    name(panel, id, "").replace('.', "_")
}

/// Полное имя атрибута: `tcp.volume.label.color`.
pub fn name(panel: Panel, id: &str, attribute: &str) -> String {
    let parts = [panel.prefix(), id, attribute];
    let known: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    known.join(".")
}
