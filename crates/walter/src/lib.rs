//! WALTER — язык раскладки тем REAPER.
//!
//! [`Program::parse`] один раз разбирает `rtconfig.txt`: раскрывает макросы и
//! `def`, строит дерево выражений и собирает макеты, параметры и настройки.
//! [`Program::evaluate`] считает координаты для заданного окружения ([`Env`]):
//! размера панели и состояния трека. Повторный расчёт не трогает исходный текст,
//! поэтому его можно вызывать на каждый кадр перетаскивания.
//!
//! Язык описан в <https://www.reaper.fm/sdk/walter/walter.php>. Основа —
//! интерпретатор `daw-theme-reaper` проекта FastTrackStudio (GPL-3.0).

mod builder;
mod env;
mod eval;
mod expr;
mod lexer;
mod macros;
mod names;
mod place;
mod program;

pub use env::Env;
pub use eval::Output;
pub use place::{Area, place};
pub use program::{CustomElement, Diagnostic, Layout, Param, Program};

/// Число значений в списке координат: `x y w h ls ts rs bs`.
pub const SLOTS: usize = 8;

/// Список координат WALTER. Пропущенные значения равны нулю.
pub type Coords = [f32; SLOTS];
