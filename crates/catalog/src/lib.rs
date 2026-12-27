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
mod extras;
mod flag;
mod format;
mod images;
mod levels;
mod panel;
mod panels;
mod property;
mod view;
mod windows;

pub use element::{
    CUSTOM_PREFIX, Element, Image, Kind, Slot, custom_image, element, elements, frame, kind, name,
};
pub use extras::{Place, partners, place};
pub use flag::{Flag, Operator, Test};
pub use format::{Axis, Format};
pub use images::MASTER_OVERLAY;
pub use levels::{
    METER_LEVELS, METER_RANGE, METER_RMS_ROW, METER_TOP, level_min_height, level_share,
};
pub use panel::Panel;
pub use property::{Property, Unit};
pub use view::{Change, View, ViewChoice};
pub use windows::{
    FOLDER_INDENT, HIDPI, ITEM_IMAGES, SCROLLBAR, Window, WindowImage, window_image, window_images,
};
