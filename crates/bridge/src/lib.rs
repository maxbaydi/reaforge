//! Связь с REAPER: запись темы в его папку и применение в открытой программе.
//!
//! [`install()`] кладёт файлы темы в `ColorThemes`. [`Bridge`] передаёт открытому
//! REAPER короткий скрипт, который перечитывает тему и отвечает, получилось ли.

mod exchange;
mod install;
mod process;

pub use exchange::{Bridge, BridgeError, ReaperInfo, Runner};
pub use install::{InstallError, Installed, ThemeFiles, install};
pub use process::{Instance, ReaperProcess, ready_instance};
