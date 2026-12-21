//! Файл проекта `*.reaforge.json`.

use std::path::{Path, PathBuf};
use std::{fs, io};

use serde_json::{Map, Value};

use crate::Project;

/// Перевод документа на следующую версию формата.
type Upgrade = fn(&mut Map<String, Value>);

/// Переходы между версиями: первый — с версии 1 на версию 2 и так далее.
const UPGRADES: &[Upgrade] = &[];

const VERSION_KEY: &str = "format";

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("не удалось открыть {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("файл проекта повреждён: {0}")]
    Syntax(#[from] serde_json::Error),
    #[error("это не проект ReaForge")]
    NotAProject,
    #[error(
        "проект создан в более новой версии ReaForge: формат {found}, поддерживается до {known}"
    )]
    Newer { found: u64, known: u64 },
}

/// Тема, с которой начинается новый проект.
const STARTER: &str = include_str!("../assets/starter.reaforge.json");

impl Project {
    pub fn starter() -> Self {
        Self::from_json(STARTER).expect("шаблон входит в программу и проверен тестом")
    }

    pub fn from_json(text: &str) -> Result<Self, LoadError> {
        let mut document: Value = serde_json::from_str(text)?;
        let fields = document.as_object_mut().ok_or(LoadError::NotAProject)?;
        upgrade(fields, UPGRADES)?;
        Ok(serde_json::from_value(document)?)
    }

    pub fn to_json(&self) -> String {
        #[derive(serde::Serialize)]
        struct Document<'a> {
            format: u64,
            #[serde(flatten)]
            project: &'a Project,
        }
        let document = Document {
            format: current_version(UPGRADES),
            project: self,
        };
        let mut text = serde_json::to_string_pretty(&document)
            .expect("модель состоит из строк, чисел и списков");
        text.push('\n');
        text
    }

    pub fn load(path: &Path) -> Result<Self, LoadError> {
        let text = fs::read_to_string(path).map_err(|source| LoadError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_json(&text)
    }

    /// Заменяет файл целиком: после сбоя остаётся либо старый проект, либо новый.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut partial = path.as_os_str().to_owned();
        partial.push(".part");
        fs::write(&partial, self.to_json())?;
        fs::rename(&partial, path)
    }
}

fn current_version(upgrades: &[Upgrade]) -> u64 {
    upgrades.len() as u64 + 1
}

/// Доводит документ до текущей версии формата.
fn upgrade(fields: &mut Map<String, Value>, upgrades: &[Upgrade]) -> Result<(), LoadError> {
    let known = current_version(upgrades);
    let version = fields.get(VERSION_KEY).and_then(Value::as_u64);
    let found = version
        .filter(|version| *version > 0)
        .ok_or(LoadError::NotAProject)?;
    if found > known {
        return Err(LoadError::Newer { found, known });
    }
    for step in &upgrades[found as usize - 1..] {
        step(fields);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_run_from_the_version_of_the_file() {
        fn mark(fields: &mut Map<String, Value>, step: &str) {
            fields["steps"].as_array_mut().unwrap().push(step.into());
        }
        let upgrades: &[Upgrade] = &[|f| mark(f, "1→2"), |f| mark(f, "2→3")];
        for (version, expected) in [
            (1, serde_json::json!(["1→2", "2→3"])),
            (2, serde_json::json!(["2→3"])),
            (3, serde_json::json!([])),
        ] {
            let mut document = serde_json::json!({"format": version, "steps": []});
            upgrade(document.as_object_mut().unwrap(), upgrades).unwrap();
            assert_eq!(document["steps"], expected, "с версии {version}");
        }
    }
}
