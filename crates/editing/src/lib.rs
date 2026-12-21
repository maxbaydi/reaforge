//! Правка панелей темы.
//!
//! Здесь нет ни окна, ни мыши: функции получают оформление панели, место, где
//! сейчас видны элементы, и меняют проект. Правка попадает туда, откуда берётся
//! видимое значение, — в основу, в правило или в выбранный макет, — поэтому
//! пользователь всегда меняет то, что видит.

mod areas;
mod arrange;
mod create;
mod groups;
mod layouts;
mod place;
mod skins;
mod snap;
mod style;
mod theme;
mod view;

pub use areas::Areas;
pub use arrange::{Edge, Layer, align, distribute, raise};
pub use create::{New, add, available, duplicate, remove};
pub use groups::{drop_spot, group, parent, put, rename_group, take_out, ungroup};
pub use layouts::{add_layout, is_free_name, remove_layout, rename_layout};
pub use place::{Grip, Hold, Side, attach, hold, resizable, resize, shift};
pub use skins::{
    add_skin, change_pictures, is_shared, own_skin, paint, remove_skin, rename_skin, skin_for,
    spread_skin,
};
pub use snap::{Line, Snapped, snap};
pub use style::{Target, add_rule, clear, origin, read, style, style_mut, write, write_visible};
pub use theme::{add_font, add_parameter, remove_font, remove_parameter, rename_parameter};
pub use view::View;
