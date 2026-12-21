//! Графика темы: картинки, которые REAPER берёт с диска.
//!
//! [`Plan`] перечисляет картинки, нужные теме, и рисует каждую в трёх масштабах
//! по виду, знаку и цвету из проекта. Рисунок строится сразу в пикселях нужного
//! масштаба, поэтому края остаются чёткими.

mod brush;
mod button;
mod fader;
mod icons;
mod knob;
mod meter;
mod paint;
mod plan;
mod plate;
mod preset;
mod raster;
mod row;
mod sample;
mod scrollbar;
mod sprite;

pub use brush::ArtError;
pub use icons::icon_svg;
pub use knob::FRAMES as KNOB_FRAMES;
pub use plan::{Plan, Slot, png};
pub use preset::{is_lit, window_icon};
pub use raster::{check, font_faces};
pub use sample::{SAMPLE_SIZE, sample};
pub use sprite::{Overlay, Sprite};
