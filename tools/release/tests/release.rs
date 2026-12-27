//! Выпуск программы: чужие лицензии и архив.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use release::{File, archive, credits, libraries, notices, online};
use serde_json::{Value, json};
use tempfile::TempDir;

/// Библиотека на диске: манифест и файлы рядом с ним.
fn library(root: &Path, name: &str, files: &[(&str, &str)]) -> Value {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        fs::write(folder.join(file), text).unwrap();
    }
    json!({
        "id": name,
        "name": name,
        "version": "1.0.0",
        "source": "registry",
        "license": "MIT",
        "repository": format!("https://example.com/{name}"),
        "manifest_path": folder.join("Cargo.toml"),
    })
}

fn node(id: &str, deps: &[(&str, Option<&str>)]) -> Value {
    let deps = deps
        .iter()
        .map(|(name, kind)| json!({"pkg": name, "dep_kinds": [{"kind": kind, "target": null}]}));
    json!({"id": id, "deps": deps.collect::<Vec<_>>()})
}

/// Программа `editor` → своя `own` → чужие `used` и `deep`; `tester` нужен
/// только тестам, `builder` — только сборке.
fn metadata(root: &Path) -> Value {
    let mut editor = library(root, "editor", &[]);
    let mut own = library(root, "own", &[("LICENSE", "своя")]);
    editor["source"] = Value::Null;
    own["source"] = Value::Null;
    json!({
        "packages": [
            editor,
            own,
            library(root, "used", &[("LICENSE-MIT", "общий текст\r\n"), ("README.md", "не то")]),
            library(root, "deep", &[("license.txt", "общий текст\n"), ("NOTICE", "особый")]),
            library(root, "bare", &[]),
            library(root, "tester", &[("LICENSE", "тест")]),
            library(root, "builder", &[("COPYING", "сборка")]),
        ],
        "resolve": {"nodes": [
            node("editor", &[("own", None), ("tester", Some("dev")), ("builder", Some("build"))]),
            node("own", &[("used", None)]),
            node("used", &[("deep", None), ("bare", None)]),
            node("deep", &[("used", None)]),
            node("bare", &[]),
            node("tester", &[]),
            node("builder", &[]),
        ]},
    })
}

#[test]
fn only_shipped_foreign_libraries_are_listed() {
    let root = TempDir::new().unwrap();
    let found = libraries(&metadata(root.path()), "editor").unwrap();
    let names: Vec<&str> = found.iter().map(|library| library.name.as_str()).collect();
    assert_eq!(names, ["bare", "deep", "used"]);
    let texts: Vec<usize> = found.iter().map(|library| library.texts.len()).collect();
    assert_eq!(texts, [0, 2, 1], "README — не лицензия");
}

#[test]
fn unknown_program_is_an_error() {
    let root = TempDir::new().unwrap();
    let error = libraries(&metadata(root.path()), "нет такой").unwrap_err();
    assert!(error.to_string().contains("нет такой"), "{error}");
}

#[test]
fn equal_licenses_are_printed_once() {
    let root = TempDir::new().unwrap();
    let text = notices(&libraries(&metadata(root.path()), "editor").unwrap());
    assert_eq!(text.matches("общий текст").count(), 1, "{text}");
    assert_eq!(text.matches("особый").count(), 1);
    for name in ["bare", "deep", "used"] {
        assert!(text.contains(&format!("{name} 1.0.0 — MIT")), "{text}");
    }
    // Без текста лицензии остаётся хотя бы ссылка на саму библиотеку.
    assert!(text.contains("https://example.com/bare"));
    assert!(!text.contains("тест") && !text.contains("сборка") && !text.contains("своя"));
}

#[test]
fn library_without_a_license_is_an_error() {
    let root = TempDir::new().unwrap();
    let mut metadata = metadata(root.path());
    metadata["packages"][4]["license"] = Value::Null;
    let error = libraries(&metadata, "editor").unwrap_err();
    assert!(error.to_string().contains("bare"), "{error}");
}

#[test]
fn archive_keeps_everything_in_one_folder() {
    let root = TempDir::new().unwrap();
    let path = root.path().join("ReaForge.zip");
    let files = [
        File::program("reaforge.exe", vec![1, 2, 3]),
        File::text("Руководство.md", "Привет"),
    ];
    archive(&path, "ReaForge 0.1.0", &files).unwrap();
    let mut zip = zip::ZipArchive::new(fs::File::open(&path).unwrap()).unwrap();
    let mut found = BTreeMap::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).unwrap();
        let mut content = Vec::new();
        entry.read_to_end(&mut content).unwrap();
        let name = entry.name().unwrap().into_owned();
        found.insert(name, (content, entry.unix_mode()));
    }
    let names: Vec<&str> = found.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "ReaForge 0.1.0/reaforge.exe",
            "ReaForge 0.1.0/Руководство.md"
        ]
    );
    let (program, mode) = &found["ReaForge 0.1.0/reaforge.exe"];
    assert_eq!(program, &[1, 2, 3]);
    assert_eq!(
        mode.unwrap() & 0o777,
        0o755,
        "программу можно запустить в Linux"
    );
    // Прежний архив заменяется целиком, а при сбое остаётся.
    archive(&path, "ReaForge 0.1.0", &files[1..]).unwrap();
    assert_eq!(
        zip::ZipArchive::new(fs::File::open(&path).unwrap())
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        fs::read_dir(root.path()).unwrap().count(),
        1,
        "временных файлов нет"
    );
}

#[test]
fn guide_in_the_archive_links_to_the_repository() {
    let text = "[![Видео](media/tutorial-en.png)](media/tutorial-en.mp4)\n\
                ![Урок](media/start-en.gif) [Выпуск](release.md#top)\n\
                [Сайт](https://example.com) [Выше](#start)";
    let page = online(text, "https://git.example/reaforge", "docs");
    assert_eq!(
        page,
        "[![Видео](https://git.example/reaforge/raw/main/docs/media/tutorial-en.png)]\
         (https://git.example/reaforge/blob/main/docs/media/tutorial-en.mp4)\n\
         ![Урок](https://git.example/reaforge/raw/main/docs/media/start-en.gif) \
         [Выпуск](https://git.example/reaforge/blob/main/docs/release.md#top)\n\
         [Сайт](https://example.com) [Выше](#start)"
    );
}

#[test]
fn credits_come_from_the_front_page() {
    let page = "# ReaForge\n\n## License and credits\n\nЧужой код.\n";
    assert_eq!(credits(page).unwrap(), "Чужой код.\n");
    assert!(credits("# ReaForge\n").is_err());
    let readme = concat!(env!("CARGO_MANIFEST_DIR"), "/../../README.md");
    let own = fs::read_to_string(readme).unwrap();
    assert!(credits(&own).unwrap().contains("FastTrackStudio"));
}
