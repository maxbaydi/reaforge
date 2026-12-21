//! Библиотека для серии тем: палитры, виды и наборы иконок.
//!
//! Заготовки не привязаны к проекту: встроенные входят в программу, свои лежат
//! в её папке данных и доступны в любой теме. В проект попадает копия, поэтому
//! готовая тема от библиотеки не зависит.

mod iconify;
mod showcase;
mod signs;
mod store;

pub use iconify::{Found, ICONIFY, IconError, Iconify};
pub use showcase::showcase;
pub use signs::{SIGN_SETS, SignSet, Signs};
pub use store::{Item, Library, Part};
