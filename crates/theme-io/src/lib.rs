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
mod groups;
mod knobs;
mod slices;

pub use color::{Color, ParseColorError};
pub use color_file::{ColorFile, Drawmode};
pub use font::{Font, FontSlot};
pub use groups::{Group, group_keys, is_color};
pub use knobs::KnobStack;
pub use slices::{Margins, Sliced};
