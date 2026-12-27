//! Из чего состоит выпуск программы: файлы, чужие лицензии, архив и установщик.

mod archive;
mod licenses;
mod linux;
mod pages;
mod windows;

use std::path::Path;

pub use archive::{File, archive, unpack};
pub use licenses::{Library, libraries, notices};
pub use linux::{Package, package};
pub use pages::{credits, online};
pub use windows::{inno_folder, installer};

pub type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

/// Что и где собирается.
#[derive(Clone, Copy, Debug)]
pub struct Release<'a> {
    /// Имя выпуска: программа, версия и система.
    pub name: &'a str,
    pub version: &'a str,
    pub repository: &'a str,
    pub processor: &'a str,
    pub root: &'a Path,
    pub target: &'a Path,
    /// Куда складываются готовые файлы.
    pub dist: &'a Path,
}
