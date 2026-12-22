//! Предпросмотр панелей темы.
//!
//! [`Board`] собирает панель тем же компилятором, что и файлы темы, и считает её
//! вычислителем WALTER. Своей раскладки у предпросмотра нет, поэтому разойтись
//! с готовой темой он не может. [`Gallery`] хранит картинки темы — те же, что уходят
//! в REAPER, — а [`PanelView`] показывает результат. Волны и огибающая рядом с
//! панелями — примеры записей из [`Voice`] и [`Curve`].

mod board;
mod digits;
mod gallery;
mod sample;
mod shown;
mod sound;
mod status;
mod view;

pub use board::{Board, Boards, Piece, Rgba, Rows, State, TextLook};
pub use gallery::Gallery;
pub use sample::Who;
pub use sound::{Curve, Peak, Voice, notes, outline, peaks};
pub use view::{Cover, PanelView, STYLE, ScrollBar, Thumb};
