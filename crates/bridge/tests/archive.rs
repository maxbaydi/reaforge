//! Тема одним файлом `.ReaperThemeZip`: такой архив REAPER открывает сам.

use std::fs;
use std::io::Read;
use std::path::Path;

use bridge::{InstallError, ThemeFiles, archive};

fn theme(name: &str, files: &[(&str, &str)]) -> ThemeFiles {
    let mut theme = ThemeFiles::new(name, "[color theme]\n");
    for (path, content) in files {
        theme.add(*path, *content);
    }
    theme
}

/// Файлы архива по порядку: путь и содержимое.
fn unpack(path: &Path) -> Vec<(String, String)> {
    let mut archive = zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).unwrap();
            let mut text = String::new();
            file.read_to_string(&mut text).unwrap();
            (file.name().unwrap().into_owned(), text)
        })
        .collect()
}

fn pair(path: &str, text: &str) -> (String, String) {
    (path.to_owned(), text.to_owned())
}

#[test]
fn holds_the_color_file_first_and_pictures_next_to_it() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Ночь.ReaperThemeZip");
    let files = [("rtconfig.txt", "version 7.0"), ("150/tcp_bg.png", "p")];
    archive(&theme("Night", &files), &path).unwrap();
    let expected = [
        pair("Night.ReaperTheme", "[color theme]\n"),
        pair("Night/150/tcp_bg.png", "p"),
        pair("Night/rtconfig.txt", "version 7.0"),
    ];
    assert_eq!(unpack(&path), expected);
}

#[test]
fn names_inside_are_latin() {
    // Имена внутри архива REAPER для Windows читает в кодировке системы.
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Ночь.ReaperThemeZip");
    archive(&theme("Ночь", &[("rtconfig.txt", "v")]), &path).unwrap();
    let folder = theme_io::image_folder("Ночь");
    let names: Vec<String> = unpack(&path).into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            format!("{folder}.ReaperTheme"),
            format!("{folder}/rtconfig.txt")
        ]
    );
}

#[test]
fn same_theme_gives_the_same_file() {
    let root = tempfile::tempdir().unwrap();
    let theme = theme("T", &[("a.png", "1"), ("b.png", "2")]);
    let [first, second] = ["1.zip", "2.zip"].map(|name| {
        let path = root.path().join(name);
        archive(&theme, &path).unwrap();
        fs::read(path).unwrap()
    });
    assert_eq!(first, second);
}

#[test]
fn failed_export_keeps_the_old_file() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("T.ReaperThemeZip");
    fs::write(&path, "прежний").unwrap();
    let error = archive(&theme("T", &[("../a.png", "1")]), &path).unwrap_err();
    assert!(matches!(error, InstallError::BadPath(_)), "{error}");
    let error = archive(&theme("a/b", &[]), &path).unwrap_err();
    assert!(matches!(error, InstallError::BadName(_)), "{error}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "прежний");

    let taken = root.path().join("папка");
    fs::create_dir(&taken).unwrap();
    let error = archive(&theme("T", &[]), &taken).unwrap_err();
    assert!(matches!(error, InstallError::Io { .. }), "{error}");
    let left: Vec<_> = fs::read_dir(root.path()).unwrap().collect();
    assert_eq!(left.len(), 2, "временных файлов не остаётся: {left:?}");
}
