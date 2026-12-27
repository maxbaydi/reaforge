//! Связь с REAPER: запись темы в его папку и применение в открытой программе.
//!
//! [`install()`] кладёт файлы темы в `ColorThemes`, [`archive()`] собирает их в один
//! файл. [`Bridge`] передаёт открытому
//! REAPER короткий скрипт, который перечитывает тему и отвечает, получилось ли.
//! Тем же путём меняются настройки вида самого REAPER, которые теме недоступны.

mod archive;
mod donors;
mod exchange;
mod install;
mod process;
mod view;

pub use archive::archive;
pub use donors::{Donor, Found, donors};
pub use exchange::{Bridge, BridgeError, ReaperInfo, Runner};
pub use install::{ARCHIVE_EXTENSION, InstallError, Installed, ThemeFiles, install};
pub use process::{Instance, ReaperProcess, ready_instance};
pub use view::{Step, steps};
