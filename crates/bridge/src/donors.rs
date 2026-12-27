//! Темы, установленные в REAPER: из них берут картинки для своей темы.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use crate::ARCHIVE_EXTENSION;

/// Папки крупных картинок темы, от лучшей к худшей, и во сколько раз они крупнее
/// обычных; обычные лежат рядом с этими папками.
const SCALES: [(&str, f32); 2] = [("200", 2.0), ("150", 1.5)];
const USUAL_SCALE: f32 = 1.0;
/// Картинки темы — всегда PNG.
const PICTURE: &str = "png";

/// Тема из папки `ColorThemes`, упакованная в один файл.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Donor {
    /// Имя, под которым тема видна в REAPER.
    pub name: String,
    archive: PathBuf,
}

/// Картинка темы: содержимое файла и во сколько раз она крупнее обычной.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub bytes: Vec<u8>,
    pub scale: f32,
}

/// Упакованные темы этой папки по алфавиту. Папки нет — тем нет.
pub fn donors(color_themes: &Path) -> Vec<Donor> {
    let Ok(entries) = fs::read_dir(color_themes) else {
        return Vec::new();
    };
    let is_archive = |path: &PathBuf| {
        let extension = path.extension().unwrap_or_default();
        path.is_file() && extension.eq_ignore_ascii_case(ARCHIVE_EXTENSION)
    };
    let mut found: Vec<Donor> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(is_archive)
        .filter_map(|archive| {
            let name = archive.file_stem()?.to_string_lossy().into_owned();
            Some(Donor { name, archive })
        })
        .collect();
    found.sort_by_key(|donor| donor.name.to_lowercase());
    found
}

impl Donor {
    /// Картинка темы по имени без расширения, в самом крупном масштабе, какой
    /// есть. `None` — такой картинки нет или архив не читается.
    pub fn picture(&self, image: &str) -> Option<Found> {
        let mut archive = ZipArchive::new(File::open(&self.archive).ok()?).ok()?;
        let wanted = format!("{image}.{PICTURE}");
        // Чем меньше номер, тем крупнее картинка.
        let rank = |path: &str| {
            let mut parts = path.rsplit(['/', '\\']);
            let file = parts.next()?;
            let folder = parts.next().unwrap_or_default();
            let scale = SCALES.iter().position(|(scale, _)| *scale == folder);
            file.eq_ignore_ascii_case(&wanted)
                .then(|| scale.unwrap_or(SCALES.len()))
        };
        let names = archive.file_names();
        let (rank, best) = names
            .filter_map(|path| {
                let path = path.ok()?;
                Some((rank(&path)?, path.into_owned()))
            })
            .min()?;
        let mut bytes = Vec::new();
        archive.by_name(&best).ok()?.read_to_end(&mut bytes).ok()?;
        let scale = SCALES.get(rank).map_or(USUAL_SCALE, |(_, scale)| *scale);
        Some(Found { bytes, scale })
    }
}
