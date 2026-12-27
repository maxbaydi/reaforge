//! Модель темы: из неё собираются файлы REAPER и рисуется предпросмотр.
//!
//! У каждой панели — элементы с базовыми свойствами и упорядоченными правилами
//! «если … то …». Макет — это обычное условие правила, поэтому макеты хранят
//! только отличия от основного вида.

mod art;
mod asset;
mod check;
mod colors;
mod file;
mod history;
mod model;
mod names;
mod palette;
mod reaper;
mod scale;
mod skin;
mod value;

pub use art::{Art, Credit, Drawing, Fit, Glyph, Icon, ParseGlyphError, Picture, Ready};
pub use asset::{File, FontFile, ParseFileError, ParseFontError};
pub use check::{Fault, Problem, suits};
pub use colors::{Area, Blend, ColorKey, Source, color_key, color_keys};
pub use file::LoadError;
pub use history::History;
pub use model::{
    Condition, Custom, Design, Element, Flow, Group, MAX_FONTS, Parameter, Project, Props, Rule,
    Settings, Style,
};
pub use palette::{Palette, Role};
pub use scale::Scale;
pub use skin::{
    ButtonSkin, FaderSkin, ItemSkin, KnobSkin, MeterSkin, PlateSkin, RowSkin, ScrollSkin, Shape,
    Skin, SkinKind,
};
pub use value::{Paint, ParsePaintError, Value};
