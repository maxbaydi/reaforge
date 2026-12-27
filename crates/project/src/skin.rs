//! Виды: как тема рисует кнопки, фейдеры, ручки, индикаторы, строки списков и
//! пластины под ними.
//!
//! Размеры — в пикселях при 100 %, доли — от 0 до 1.

use serde::{Deserialize, Serialize};

use crate::{Paint, Role};

/// Вид с именем, под которым его выбирают.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Skin {
    pub id: String,
    #[serde(flatten)]
    pub shape: Shape,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shape {
    Button(ButtonSkin),
    Fader(FaderSkin),
    Knob(KnobSkin),
    Meter(MeterSkin),
    Row(RowSkin),
    Plate(PlateSkin),
    Item(ItemSkin),
    Scroll(ScrollSkin),
}

/// Вид одного рода.
pub trait SkinKind: Clone + Default {
    /// `None` — это вид другого рода.
    fn of(shape: &Shape) -> Option<&Self>;
}

macro_rules! skin_kind {
    ($($type:ident is $variant:ident with $($paint:ident),*;)*) => {
        $(impl SkinKind for $type {
            fn of(shape: &Shape) -> Option<&Self> {
                match shape {
                    Shape::$variant(skin) => Some(skin),
                    _ => None,
                }
            }
        })*

        impl Shape {
            /// Все цвета вида.
            pub fn paints(&self) -> Vec<Paint> {
                match self {
                    $(Self::$variant(skin) => vec![$(skin.$paint),*],)*
                }
            }
        }
    };
}

impl Shape {
    /// Главный цвет вида: первое, что хочется перекрасить. У клипа его нет — цвет
    /// клипа задают трек и цвета окон.
    pub fn main_paint(&self) -> Option<Paint> {
        self.clone().main_paint_mut().copied()
    }

    pub fn main_paint_mut(&mut self) -> Option<&mut Paint> {
        match self {
            Self::Button(skin) => Some(&mut skin.face),
            Self::Fader(skin) => Some(&mut skin.thumb),
            Self::Knob(skin) => Some(&mut skin.body),
            Self::Meter(skin) => Some(&mut skin.low),
            Self::Row(skin) => Some(&mut skin.on),
            Self::Plate(skin) => Some(&mut skin.face),
            Self::Item(_) => None,
            Self::Scroll(skin) => Some(&mut skin.thumb),
        }
    }
}

skin_kind! {
    ButtonSkin is Button with face, ink, border;
    FaderSkin is Fader with groove, thumb, border, mark, fill;
    KnobSkin is Knob with body, border, pointer, lit, unlit;
    MeterSkin is Meter with low, mid, high, background, armed;
    RowSkin is Row with on, bypass, offline, empty;
    PlateSkin is Plate with face, border;
    ItemSkin is Item with border, selected;
    ScrollSkin is Scroll with track, thumb, ink, border;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ButtonSkin {
    pub radius: f32,
    /// Отступ рисунка от края кнопки.
    pub inset: f32,
    pub face: Paint,
    pub ink: Paint,
    pub border: Paint,
    pub border_width: f32,
    /// Насколько заметен объём: переход цвета и блик сверху.
    pub relief: f32,
    /// Размер тени под кнопкой.
    pub shadow: f32,
    /// Размер знака от меньшей стороны кнопки.
    pub glyph_size: f32,
    /// Толщина линий знака.
    pub stroke: f32,
    /// Насколько кнопка светлеет под указателем и темнеет при нажатии.
    pub hover: f32,
    pub press: f32,
    /// Включённая кнопка светится целиком. Иначе цвет меняет только знак.
    pub lit_face: bool,
    /// Стороны, к которым вплотную примыкает соседняя кнопка: углы у них не
    /// скругляются, и кнопки читаются как одна группа.
    pub flat_left: bool,
    pub flat_right: bool,
    pub flat_top: bool,
    pub flat_bottom: bool,
}

impl Default for ButtonSkin {
    fn default() -> Self {
        Self {
            radius: 3.0,
            inset: 0.0,
            face: Paint::role(Role::Control),
            ink: Paint::role(Role::Text),
            border: Paint::role(Role::Line),
            border_width: 1.0,
            relief: 0.35,
            shadow: 0.0,
            glyph_size: 0.62,
            stroke: 1.6,
            hover: 0.12,
            press: 0.2,
            lit_face: true,
            flat_left: false,
            flat_right: false,
            flat_top: false,
            flat_bottom: false,
        }
    }
}

/// Жёлоб и движок.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct FaderSkin {
    pub groove: Paint,
    pub groove_width: f32,
    pub thumb: Paint,
    /// Поперечный размер движка от ширины фейдера.
    pub thumb_size: f32,
    /// Во сколько раз движок длиннее своей ширины.
    pub thumb_aspect: f32,
    pub radius: f32,
    pub border: Paint,
    /// Черта посередине движка.
    pub mark: Paint,
    pub relief: f32,
    pub shadow: f32,
    /// От начала хода до движка тянется полоса.
    pub filled: bool,
    pub fill: Paint,
    /// Толщина полосы от ширины фейдера, но не шире движка. Ноль — с движок.
    pub fill_width: f32,
}

impl Default for FaderSkin {
    fn default() -> Self {
        Self {
            groove: Paint::role(Role::Field),
            groove_width: 4.0,
            thumb: Paint::role(Role::TextQuiet),
            thumb_size: 0.7,
            thumb_aspect: 1.5,
            radius: 3.0,
            border: Paint::role(Role::Line),
            mark: Paint::role(Role::Line),
            relief: 0.5,
            shadow: 2.0,
            filled: false,
            fill: Paint::role(Role::Accent),
            fill_width: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct KnobSkin {
    pub body: Paint,
    pub border: Paint,
    pub pointer: Paint,
    pub pointer_width: f32,
    pub relief: f32,
    /// Толщина дуги вокруг ручки. Ноль — дуги нет.
    pub arc: f32,
    /// Пройденная и оставшаяся часть дуги.
    pub lit: Paint,
    pub unlit: Paint,
}

impl Default for KnobSkin {
    fn default() -> Self {
        Self {
            body: Paint::role(Role::Control),
            border: Paint::role(Role::Line),
            pointer: Paint::role(Role::TextBright),
            pointer_width: 1.6,
            relief: 0.5,
            arc: 2.0,
            lit: Paint::role(Role::Accent),
            unlit: Paint::role(Role::Field),
        }
    }
}

/// Индикатор уровня.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct MeterSkin {
    pub low: Paint,
    pub mid: Paint,
    pub high: Paint,
    /// Где начинаются средняя и верхняя зоны.
    pub mid_at: f32,
    pub high_at: f32,
    /// Плавный переход между зонами вместо резких границ.
    pub smooth: bool,
    pub background: Paint,
    /// Яркость погасшей части.
    pub unlit: f32,
    /// Оттенок погасшей части, когда у трека включена запись.
    pub armed: Paint,
    /// Длина сегмента. Ноль — полоса сплошная.
    pub segment: f32,
    pub segment_gap: f32,
    /// Деления на уровнях шкалы.
    pub ticks: bool,
    pub tick: Paint,
    /// Выпуклость каждого канала.
    pub relief: f32,
}

impl Default for MeterSkin {
    fn default() -> Self {
        Self {
            low: Paint::role(Role::MeterLow),
            mid: Paint::role(Role::MeterMid),
            high: Paint::role(Role::MeterHigh),
            mid_at: 0.7,
            high_at: 0.9,
            smooth: false,
            background: Paint::role(Role::Field),
            unlit: 0.16,
            armed: Paint::role(Role::Record),
            segment: 0.0,
            segment_gap: 1.0,
            ticks: false,
            tick: Paint::role(Role::TextQuiet),
            relief: 0.0,
        }
    }
}

/// Строка списка эффектов и посылов.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct RowSkin {
    pub radius: f32,
    /// Промежуток между строками.
    pub gap: f32,
    pub on: Paint,
    pub bypass: Paint,
    pub offline: Paint,
    pub empty: Paint,
    pub hover: f32,
}

/// Непрозрачность строк, которые не работают.
const DIMMED: u8 = 0x60;

impl Default for RowSkin {
    fn default() -> Self {
        let dimmed = |role| Paint::Role {
            role,
            alpha: DIMMED,
        };
        Self {
            radius: 2.0,
            gap: 1.0,
            on: Paint::role(Role::Control),
            bypass: dimmed(Role::Control),
            offline: dimmed(Role::Record),
            empty: dimmed(Role::Field),
            hover: 0.12,
        }
    }
}

/// Пластина: фон панели, поля, имени или списка.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct PlateSkin {
    pub radius: f32,
    /// Отступ рисунка от края места.
    pub inset: f32,
    pub face: Paint,
    pub border: Paint,
    pub border_width: f32,
    /// Насколько заметен объём: переход цвета и светлая кромка сверху.
    pub relief: f32,
    /// Пластина утоплена, как экран прибора: вместо кромки сверху лежит тень.
    pub sunken: bool,
}

impl Default for PlateSkin {
    fn default() -> Self {
        Self {
            radius: 0.0,
            inset: 0.0,
            face: Paint::role(Role::Panel),
            border: Paint::role(Role::Line),
            border_width: 0.0,
            relief: 0.3,
            sunken: false,
        }
    }
}

impl PlateSkin {
    /// Цвет пластины в этом состоянии: у выделенной он свой.
    pub fn face_of(&self, state: &str) -> Paint {
        match state.ends_with("selected") {
            true => Paint::role(Role::Selected),
            false => self.face,
        }
    }
}

/// Клип в аранжировке. Его цвет задают трек и цвета окон, вид ложится сверху.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ItemSkin {
    pub radius: f32,
    /// Просвет вокруг клипа: он отделяет соседние клипы и дорожки.
    pub gap: f32,
    pub border: Paint,
    pub border_width: f32,
    /// Рамка выделенного клипа.
    pub selected: Paint,
    /// Насколько выделенный клип светлее обычного: доля белого поверх его цвета.
    pub selected_light: f32,
    /// Насколько заметен объём: светлее сверху, темнее снизу.
    pub relief: f32,
}

impl Default for ItemSkin {
    fn default() -> Self {
        Self {
            radius: 0.0,
            gap: 0.0,
            border: Paint::role(Role::Ground),
            border_width: 0.0,
            selected: Paint::role(Role::TextBright),
            selected_light: 0.0,
            relief: 0.0,
        }
    }
}

/// Полоса прокрутки: дорожка, ползунок и кнопки по краям.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ScrollSkin {
    pub track: Paint,
    pub thumb: Paint,
    /// Стрелки, «плюс» и «минус» на кнопках.
    pub ink: Paint,
    pub arrows: bool,
    pub radius: f32,
    /// Отступ ползунка от краёв дорожки.
    pub inset: f32,
    pub border: Paint,
    pub border_width: f32,
    /// Насколько заметен объём ползунка.
    pub relief: f32,
}

impl Default for ScrollSkin {
    fn default() -> Self {
        Self {
            track: Paint::role(Role::Ground),
            thumb: Paint::role(Role::Control),
            ink: Paint::role(Role::TextQuiet),
            arrows: true,
            radius: 4.5,
            inset: 4.0,
            border: Paint::role(Role::Line),
            border_width: 0.0,
            relief: 0.0,
        }
    }
}
