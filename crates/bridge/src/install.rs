//! Запись темы в `ColorThemes`.
//!
//! В папке картинок хранится список файлов, записанных ReaForge. По нему
//! удаляются устаревшие файлы и узнаются свои темы: чужую тему с тем же именем
//! программа не трогает.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{fs, io};

pub(crate) const COLOR_EXTENSION: &str = "ReaperTheme";
/// Расширение темы, собранной в один файл.
pub const ARCHIVE_EXTENSION: &str = "ReaperThemeZip";
const MANIFEST: &str = ".reaforge";

/// Имена, занятые Windows: файл с таким именем создать нельзя.
const RESERVED_NAMES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Готовая тема в памяти.
#[derive(Clone, Debug)]
pub struct ThemeFiles {
    pub(crate) name: String,
    pub(crate) colors: Vec<u8>,
    /// Путь внутри папки картинок через `/` → содержимое.
    pub(crate) files: BTreeMap<String, Vec<u8>>,
}

impl ThemeFiles {
    /// `colors` — содержимое `.ReaperTheme`.
    pub fn new(name: impl Into<String>, colors: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            colors: colors.into(),
            files: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, path: impl Into<String>, content: impl Into<Vec<u8>>) {
        self.files.insert(path.into(), content.into());
    }

    /// Можно ли записать такую тему на диск.
    pub(crate) fn check(&self) -> Result<(), InstallError> {
        if !is_file_name(&self.name) {
            return Err(InstallError::BadName(self.name.clone()));
        }
        let bad_path = |path: &&String| !path.split('/').all(is_file_name) || *path == MANIFEST;
        match self.files.keys().find(bad_path) {
            Some(path) => Err(InstallError::BadPath(path.clone())),
            None => Ok(()),
        }
    }
}

/// Итог записи.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    /// Файл `.ReaperTheme`, который открывает REAPER.
    pub path: PathBuf,
    /// Сколько файлов изменилось: одинаковые не переписываются.
    pub written: usize,
    pub removed: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("имя темы «{0}» не подходит для файла")]
    BadName(String),
    #[error("недопустимый путь файла темы: «{0}»")]
    BadPath(String),
    #[error("тема «{0}» уже есть и создана не в ReaForge — выберите другое имя")]
    NameTaken(String),
    #[error("не удалось записать {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
}

pub fn install(theme: &ThemeFiles, color_themes: &Path) -> Result<Installed, InstallError> {
    theme.check()?;
    let folder = color_themes.join(theme_io::image_folder(&theme.name));
    let path = with_extension(color_themes, &theme.name, COLOR_EXTENSION);
    let archive = with_extension(color_themes, &theme.name, ARCHIVE_EXTENSION);
    let manifest = folder.join(MANIFEST);
    let previous = match fs::read_to_string(&manifest) {
        Ok(text) => text.lines().map(str::to_owned).collect(),
        Err(_) if folder.exists() || path.exists() || archive.exists() => {
            return Err(InstallError::NameTaken(theme.name.clone()));
        }
        Err(_) => BTreeSet::new(),
    };
    let current: BTreeSet<String> = theme.files.keys().cloned().collect();

    // Пока файлы пишутся, список содержит и старые, и новые: после сбоя
    // следующая запись доведёт дело до конца.
    write(&manifest, &list(previous.union(&current)))?;
    let mut written = 0;
    for (relative, content) in &theme.files {
        written += usize::from(write(&folder.join(relative), content)?);
    }
    written += usize::from(write(&path, &theme.colors)?);

    let mut removed = 0;
    for stale in previous.difference(&current) {
        removed += usize::from(remove(&folder.join(stale))?);
    }
    write(&manifest, &list(current.iter()))?;
    Ok(Installed {
        path,
        written,
        removed,
    })
}

/// Расширение добавляется к имени целиком: в «Тема 1.5» точка — часть имени.
fn with_extension(folder: &Path, name: &str, extension: &str) -> PathBuf {
    folder.join(format!("{name}.{extension}"))
}

fn is_file_name(name: &str) -> bool {
    let forbidden = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    let stem = name.split('.').next().unwrap_or_default().to_lowercase();
    !name.is_empty()
        && name.trim() == name
        && !name.ends_with('.')
        && !name.contains(forbidden)
        && !RESERVED_NAMES.contains(&stem.as_str())
}

fn list<'a>(paths: impl Iterator<Item = &'a String>) -> Vec<u8> {
    paths
        .flat_map(|path| [path.as_str(), "\n"])
        .collect::<String>()
        .into_bytes()
}

/// Записывает файл, если он изменился. Замена происходит целиком, чтобы REAPER
/// не прочитал половину картинки.
pub(crate) fn write(path: &Path, content: &[u8]) -> Result<bool, InstallError> {
    if fs::read(path).is_ok_and(|existing| existing == content) {
        return Ok(false);
    }
    let mut partial = path.as_os_str().to_owned();
    partial.push(".part");
    let write_whole = || {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&partial, content)?;
        fs::rename(&partial, path)
    };
    if let Err(error) = write_whole() {
        // Недописанный файл никому не нужен; причина уже известна.
        let _ = fs::remove_file(&partial);
        return Err(io_error(path)(error));
    }
    Ok(true)
}

fn remove(path: &Path) -> Result<bool, InstallError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error(path)(error)),
    }
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> InstallError {
    let path = path.to_path_buf();
    move |source| InstallError::Io { path, source }
}
