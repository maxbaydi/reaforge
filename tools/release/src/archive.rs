//! Файлы выпуска: в архиве или в папке.

use std::fs;
use std::io::{self, Cursor, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{System, ZipWriter};

use crate::Outcome;

/// Права файла в Linux: программу можно запустить, остальное — только читать.
const PROGRAM: u32 = 0o755;
const PLAIN: u32 = 0o644;

#[derive(Clone, Debug)]
pub struct File {
    name: String,
    content: Vec<u8>,
    mode: u32,
}

impl File {
    pub fn program(name: &str, content: Vec<u8>) -> Self {
        Self {
            name: name.to_owned(),
            content,
            mode: PROGRAM,
        }
    }

    pub fn plain(name: &str, content: Vec<u8>) -> Self {
        Self {
            name: name.to_owned(),
            content,
            mode: PLAIN,
        }
    }

    pub fn text(name: &str, content: &str) -> Self {
        Self::plain(name, content.as_bytes().to_vec())
    }

    /// Тот же файл в другом месте.
    pub fn renamed(&self, name: &str) -> Self {
        Self {
            name: name.to_owned(),
            ..self.clone()
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn content(&self) -> &[u8] {
        &self.content
    }
}

/// Складывает файлы в архив. Прежний архив заменяется, когда новый готов.
pub fn archive(path: &Path, folder: &str, files: &[File]) -> Outcome<()> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    for file in files {
        // Без указания системы Windows не запишет права файлов.
        let options = SimpleFileOptions::default()
            .system(System::Unix)
            .unix_permissions(file.mode);
        archive.start_file(format!("{folder}/{}", file.name), options)?;
        archive.write_all(&file.content)?;
    }
    let part = path.with_extension("part");
    fs::write(&part, archive.finish()?.into_inner())?;
    fs::rename(&part, path)?;
    Ok(())
}

/// Раскладывает файлы в папку. Всё, что было в ней раньше, удаляется.
pub fn unpack(folder: &Path, files: &[File]) -> io::Result<()> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    for file in files {
        let path = folder.join(&file.name);
        fs::create_dir_all(path.parent().unwrap_or(folder))?;
        fs::write(&path, &file.content)?;
        allow(&path, file.mode)?;
    }
    Ok(())
}

#[cfg(unix)]
fn allow(path: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

/// В Windows права файла задаёт папка.
#[cfg(not(unix))]
fn allow(_path: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}
