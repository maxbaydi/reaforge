//! Файлы темы REAPER: цвета и шрифты `.ReaperTheme`, служебные линии картинок.
//!
//! ReaForge делает только свои темы, поэтому файлы темы здесь создаются
//! целиком, а чужие не читаются.
//!
//! Разбор служебных линий и таблицы ключей — из `daw-theme-reaper` и
//! `fts-themer` проекта FastTrackStudio (GPL-3.0).

mod color;
mod color_file;
mod font;
mod knobs;
mod marks;
mod slices;

pub use color::{Color, ParseColorError};
pub use color_file::{ColorFile, Drawmode, image_folder};
pub use font::{Font, FontSlot};
pub use knobs::KnobStack;
pub use marks::{with_end_extent, with_margins, with_side_extent, without_marks};
pub use slices::{Margins, Sliced};
