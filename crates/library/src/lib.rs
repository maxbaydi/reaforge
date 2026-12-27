//! Библиотека для серии тем: палитры, виды и наборы иконок.
//!
//! Заготовки не привязаны к проекту: встроенные входят в программу, свои лежат
//! в её папке данных и доступны в любой теме. В проект попадает копия, поэтому
//! готовая тема от библиотеки не зависит.

mod iconify;
mod own;
mod showcase;
mod signs;
mod snapshot;
mod store;

pub use iconify::{Found, ICONIFY, IconError, Iconify};
pub use own::{OWN, Purpose, Sorted, sort_out, words};
pub use showcase::{cube, showcase, studio};
pub use signs::{SIGN_SETS, SignSet, Signs};
pub use snapshot::palette_of;
pub use store::{Item, Library, Part};
