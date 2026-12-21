//! Предпросмотр панелей темы.
//!
//! [`Board`] собирает панель тем же компилятором, что и файлы темы, и считает её
//! вычислителем WALTER. Своей раскладки у предпросмотра нет, поэтому разойтись
//! с готовой темой он не может. [`Gallery`] хранит картинки темы — те же, что уходят
//! в REAPER, — а [`PanelView`] показывает результат.

mod board;
mod gallery;
mod sample;
mod shown;
mod view;

pub use board::{Board, Piece, Rgba, State, TextLook};
pub use gallery::Gallery;
pub use view::{PanelView, STYLE, Thumb};
