//! Связь с REAPER: запись темы в его папку и применение в открытой программе.
//!
//! [`install()`] кладёт файлы темы в `ColorThemes`, [`archive()`] собирает их в один
//! файл. [`Bridge`] передаёт открытому
//! REAPER короткий скрипт, который перечитывает тему и отвечает, получилось ли.

mod archive;
mod exchange;
mod install;
mod process;

pub use archive::archive;
pub use exchange::{Bridge, BridgeError, ReaperInfo, Runner};
pub use install::{ARCHIVE_EXTENSION, InstallError, Installed, ThemeFiles, install};
pub use process::{Instance, ReaperProcess, ready_instance};
