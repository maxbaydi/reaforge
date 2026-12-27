//! Темы, установленные в REAPER, как источник картинок для своей темы.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use bridge::donors;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// Архив темы с такими файлами.
fn theme(folder: &Path, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
    let path = folder.join(format!("{name}.ReaperThemeZip"));
    let mut archive = ZipWriter::new(File::create(&path).expect("архив создаётся"));
    for (file, content) in files {
        archive
            .start_file(*file, SimpleFileOptions::default())
            .expect("файл начинается");
        archive.write_all(content).expect("файл пишется");
    }
    archive.finish().expect("архив дописывается");
    path
}

fn names(folder: &Path) -> Vec<String> {
    donors(folder).into_iter().map(|donor| donor.name).collect()
}

#[test]
fn only_theme_archives_are_listed_by_name() {
    let folder = tempfile::tempdir().unwrap();
    theme(folder.path(), "Яркая", &[]);
    theme(folder.path(), "Default_7.0", &[]);
    theme(folder.path(), "альфа", &[]);
    fs::write(folder.path().join("Своя.ReaperTheme"), "[color theme]").unwrap();
    fs::create_dir(folder.path().join("Папка.ReaperThemeZip")).unwrap();
    assert_eq!(names(folder.path()), ["Default_7.0", "альфа", "Яркая"]);
}

#[test]
fn a_missing_folder_has_no_themes() {
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(names(&folder.path().join("нет")), Vec::<String>::new());
}

#[test]
fn the_largest_picture_is_taken() {
    let folder = tempfile::tempdir().unwrap();
    theme(
        folder.path(),
        "Три масштаба",
        &[
            ("Images/track_mute_off.png", b"100"),
            ("Images/150/track_mute_off.png", b"150"),
            ("Images/200/track_mute_off.png", b"200"),
            ("Images/200/track_solo_off.png", b"solo"),
        ],
    );
    theme(
        folder.path(),
        "Один масштаб",
        &[("Тема/track_mute_off.png", b"100")],
    );
    theme(
        folder.path(),
        "Полтора",
        &[
            ("Images/track_mute_off.png", b"100"),
            ("Images/150/track_mute_off.png", b"150"),
        ],
    );
    let found = donors(folder.path());
    let picture = |at: usize| {
        let picture = found[at].picture("track_mute_off").expect("картинка есть");
        (picture.bytes, picture.scale)
    };
    assert_eq!(found[0].name, "Один масштаб");
    assert_eq!(picture(0), (b"100".to_vec(), 1.0));
    assert_eq!(picture(1), (b"150".to_vec(), 1.5));
    assert_eq!(picture(2), (b"200".to_vec(), 2.0));
}

#[test]
fn letter_case_of_the_file_does_not_matter() {
    let folder = tempfile::tempdir().unwrap();
    theme(
        folder.path(),
        "Тема",
        &[("Images/TRACK_Mute_Off.PNG", b"x")],
    );
    let found = donors(folder.path());
    let picture = found[0].picture("track_mute_off").expect("картинка есть");
    assert_eq!(picture.bytes, b"x");
}

#[test]
fn a_longer_name_is_another_picture() {
    let folder = tempfile::tempdir().unwrap();
    theme(
        folder.path(),
        "Тема",
        &[("Images/track_mute_off_ol.png", b"x")],
    );
    assert_eq!(donors(folder.path())[0].picture("track_mute_off"), None);
}

#[test]
fn a_theme_without_the_picture_gives_nothing() {
    let folder = tempfile::tempdir().unwrap();
    theme(
        folder.path(),
        "Тема",
        &[("Images/track_solo_off.png", b"x")],
    );
    assert_eq!(donors(folder.path())[0].picture("track_mute_off"), None);
}

#[test]
fn a_broken_archive_gives_nothing() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("Битая.ReaperThemeZip"), "не архив").unwrap();
    let found = donors(folder.path());
    assert_eq!(found.len(), 1, "в списке она есть: её видно в REAPER");
    assert_eq!(found[0].picture("track_mute_off"), None);
}
