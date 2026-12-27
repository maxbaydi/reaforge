//! Графика темы: картинки, которые REAPER берёт с диска.
//!
//! [`Plan`] перечисляет картинки, нужные теме, и рисует каждую в трёх масштабах
//! по виду, знаку и цвету из проекта. Рисунок строится сразу в пикселях нужного
//! масштаба, поэтому края остаются чёткими.

mod brush;
mod button;
mod fader;
mod fonts;
mod icons;
mod item;
mod knob;
mod measure;
mod meter;
mod paint;
mod plan;
mod plate;
mod preset;
mod raster;
mod ready;
mod row;
mod sample;
mod scrollbar;
mod sprite;

pub use brush::ArtError;
pub use fonts::{
    BUNDLED_FONTS, bundled_fonts, face_name, font_faces, reaper_font_folders, same_face,
};
pub use icons::icon_svg;
pub use knob::FRAMES as KNOB_FRAMES;
pub use plan::{FILL_REACH, Plan, Slot, images, kin, png};
pub use preset::{ButtonSign, buttons, is_lit, window_icon};
pub use raster::{check, is_solid};
pub use ready::takes_ready;
pub use sample::{SAMPLE_SIZE, sample};
pub use sprite::{Overlay, Sprite};
