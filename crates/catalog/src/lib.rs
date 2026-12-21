//! Справочник элементов панелей REAPER.
//!
//! Какие элементы есть у каждой панели, что в них можно менять, какими
//! картинками они рисуются и в каких состояниях бывают. Справочник общий для
//! модели темы, компилятора, предпросмотра и редактора: новый элемент или
//! свойство достаточно описать здесь.
//!
//! Составлен по <https://www.reaper.fm/sdk/walter/walter.php> и
//! <https://www.reaper.fm/sdk/walter/images.php>.

mod element;
mod flag;
mod format;
mod images;
mod panel;
mod panels;
mod property;
mod windows;

pub use element::{
    CUSTOM_PREFIX, Element, Image, Kind, Slot, custom_image, element, elements, frame, kind, name,
};
pub use flag::{Flag, Operator, Test};
pub use format::{Axis, Format};
pub use panel::Panel;
pub use property::{Property, Unit};
pub use windows::{
    FOLDER_INDENT, HIDPI, ITEM_IMAGES, SCROLLBAR, Window, WindowImage, window_images,
};
