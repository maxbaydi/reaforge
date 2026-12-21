//! Настройки программы и её папка данных.

use std::fs;
use std::path::PathBuf;

use library::{ICONIFY, Library};
use serde::{Deserialize, Serialize};

use crate::text::Language;

/// Другая папка данных: так тесты не трогают настройки пользователя.
const FOLDER_VARIABLE: &str = "REAFORGE_DATA";
/// Другой каталог иконок: тестам не нужна сеть.
const ICONS_VARIABLE: &str = "REAFORGE_ICONS";
const FOLDER: &str = "ReaForge";
const LIBRARY: &str = "library";
const FILE: &str = "settings.json";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Option<Language>,
    /// Проект, который был открыт последним.
    pub last_project: Option<PathBuf>,
    /// Показаны ли редкие настройки.
    pub advanced: bool,
    /// На холсте одна панель крупно, а не всё окно REAPER.
    pub single: bool,
}

pub fn folder() -> PathBuf {
    match std::env::var_os(FOLDER_VARIABLE) {
        Some(folder) => folder.into(),
        None => dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join(FOLDER),
    }
}

/// Заготовки, общие для всех проектов.
pub fn library() -> Library {
    Library::new(folder().join(LIBRARY))
}

/// Адрес каталога иконок.
pub fn icons() -> String {
    std::env::var(ICONS_VARIABLE).unwrap_or_else(|_| ICONIFY.to_owned())
}

/// Нечитаемые настройки равны настройкам по умолчанию: из-за них программа
/// открываться не перестанет.
pub fn load() -> Settings {
    let text = fs::read_to_string(folder().join(FILE)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

/// Меняет и сохраняет настройки. Если записать их не удалось, программа
/// работает дальше: в следующий раз она просто не вспомнит выбор.
pub fn change(change: impl FnOnce(&mut Settings)) {
    let mut settings = load();
    change(&mut settings);
    if let Ok(text) = serde_json::to_string_pretty(&settings) {
        let folder = folder();
        let _ = fs::create_dir_all(&folder).and_then(|()| fs::write(folder.join(FILE), text));
    }
}
