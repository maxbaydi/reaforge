//! Запись темы в папку ColorThemes.

use std::fs;
use std::path::Path;

use bridge::{InstallError, ThemeFiles, install};

fn theme(name: &str, files: &[(&str, &str)]) -> ThemeFiles {
    let mut theme = ThemeFiles::new(name, "[color theme]\n");
    for (path, content) in files {
        theme.add(*path, *content);
    }
    theme
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn writes_color_file_and_image_folder() {
    let root = tempfile::tempdir().unwrap();
    let files = [("rtconfig.txt", "version 7.0"), ("150/tcp_bg.png", "p")];
    let done = install(&theme("Моя тема", &files), root.path()).unwrap();
    assert_eq!(done.path, root.path().join("Моя тема.ReaperTheme"));
    assert_eq!(read(root.path(), "Моя тема.ReaperTheme"), "[color theme]\n");
    // Папку с русским именем REAPER не находит, поэтому у неё имя латинское.
    let folder = theme_io::image_folder("Моя тема");
    assert_eq!(read(root.path(), &format!("{folder}/150/tcp_bg.png")), "p");
    assert_eq!((done.written, done.removed), (3, 0));
}

#[test]
fn second_install_touches_only_changes() {
    let root = tempfile::tempdir().unwrap();
    install(
        &theme("T", &[("a.png", "1"), ("b.png", "2"), ("150/c.png", "3")]),
        root.path(),
    )
    .unwrap();
    let done = install(
        &theme("T", &[("a.png", "1"), ("b.png", "new")]),
        root.path(),
    )
    .unwrap();
    assert_eq!((done.written, done.removed), (1, 1));
    assert_eq!(read(root.path(), "T/b.png"), "new");
    assert!(!root.path().join("T/150/c.png").exists());
}

#[test]
fn files_added_by_the_user_survive() {
    let root = tempfile::tempdir().unwrap();
    install(&theme("T", &[("a.png", "1")]), root.path()).unwrap();
    fs::write(root.path().join("T/notes.txt"), "моё").unwrap();
    install(&theme("T", &[("b.png", "1")]), root.path()).unwrap();
    assert_eq!(read(root.path(), "T/notes.txt"), "моё");
}

#[test]
fn never_overwrites_a_theme_it_did_not_make() {
    for existing in [
        "Default/rtconfig.txt",
        "Default.ReaperTheme",
        "Default.ReaperThemeZip",
    ] {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(existing);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "чужое").unwrap();
        let result = install(&theme("Default", &[("rtconfig.txt", "x")]), root.path());
        assert!(
            matches!(result, Err(InstallError::NameTaken(_))),
            "{existing}: {result:?}"
        );
        assert_eq!(read(root.path(), existing), "чужое");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1, "{existing}");
    }
}

#[test]
fn bad_names_are_rejected() {
    let root = tempfile::tempdir().unwrap();
    for name in [
        "",
        " ",
        "a/b",
        "a\\b",
        "..",
        "a:b",
        "a?",
        "конец.",
        " пробел",
        "CON",
        "nul.txt",
    ] {
        let result = install(&theme(name, &[]), root.path());
        assert!(
            matches!(result, Err(InstallError::BadName(_))),
            "{name:?}: {result:?}"
        );
    }
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn files_cannot_leave_the_theme_folder() {
    let root = tempfile::tempdir().unwrap();
    for path in [
        "../evil.png",
        "/abs.png",
        "C:\\x.png",
        "150/../../x.png",
        "",
    ] {
        let result = install(&theme("T", &[(path, "x")]), root.path());
        assert!(
            matches!(result, Err(InstallError::BadPath(_))),
            "{path:?}: {result:?}"
        );
    }
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn color_themes_folder_is_created() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("ColorThemes");
    install(&theme("T", &[]), &folder).unwrap();
    assert!(folder.join("T.ReaperTheme").is_file());
}
