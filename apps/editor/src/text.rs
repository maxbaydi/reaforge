//! Язык интерфейса.
//!
//! Перевод стоит рядом с исходной надписью: `t("Сохранить", "Save")`. Так его
//! нельзя забыть, а смена языка сразу обновляет всё окно.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Russian,
    English,
}

pub static LANGUAGE: GlobalSignal<Language> =
    Signal::global(|| settings::load().language.unwrap_or_else(Language::system));

impl Language {
    pub const ALL: [Self; 2] = [Self::Russian, Self::English];

    /// Язык системы; всё, кроме русского, — английский.
    fn system() -> Self {
        match sys_locale::get_locale() {
            Some(locale) if locale.starts_with("ru") => Self::Russian,
            _ => Self::English,
        }
    }

    pub fn choose<T>(self, russian: T, english: T) -> T {
        match self {
            Self::Russian => russian,
            Self::English => english,
        }
    }

    /// Переключает язык и запоминает выбор.
    pub fn switch() {
        let next = LANGUAGE().choose(Self::English, Self::Russian);
        *LANGUAGE.write() = next;
        settings::change(|settings| settings.language = Some(next));
    }
}

/// Надпись на выбранном языке.
pub fn t<T>(russian: T, english: T) -> T {
    LANGUAGE().choose(russian, english)
}
