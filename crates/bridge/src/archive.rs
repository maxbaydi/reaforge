//! Тема одним файлом: архив, который REAPER открывает сам.

use std::io::{self, Cursor, Write};
use std::path::Path;

use zip::ZipWriter;
use zip::write::{FileOptions, SimpleFileOptions};

use crate::install::{COLOR_EXTENSION, InstallError, ThemeFiles, write};

/// Записывает тему в архив `.ReaperThemeZip`. Прежний файл заменяется целиком.
pub fn archive(theme: &ThemeFiles, path: &Path) -> Result<(), InstallError> {
    theme.check()?;
    let content = pack(theme).map_err(|error| InstallError::Io {
        path: path.to_path_buf(),
        source: io::Error::from(error),
    })?;
    write(path, &content)?;
    Ok(())
}

fn pack(theme: &ThemeFiles) -> zip::result::ZipResult<Vec<u8>> {
    // Время у всех файлов одно, поэтому одинаковые темы дают одинаковый архив.
    const OPTIONS: SimpleFileOptions = FileOptions::DEFAULT;
    let folder = theme_io::image_folder(&theme.name);
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    archive.start_file(format!("{folder}.{COLOR_EXTENSION}"), OPTIONS)?;
    archive.write_all(&theme.colors)?;
    for (relative, content) in &theme.files {
        archive.start_file(format!("{folder}/{relative}"), OPTIONS)?;
        archive.write_all(content)?;
    }
    Ok(archive.finish()?.into_inner())
}
