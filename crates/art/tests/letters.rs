//! Буква на кнопке пишется шрифтом темы — и тем, что REAPER носит с собой, и тем,
//! что лежит в проекте файлом. Иначе холст показал бы одно, а REAPER другое.
#![cfg(windows)]

use std::fs;
use std::path::Path;

use art::{Plan, face_name};
use image::RgbaImage;
use project::{FontFile, Glyph, Picture, Project, Scale};

const BUTTON: &str = "track_mute_off";
/// Папка, в которой REAPER держит свои шрифты.
const REAPER: &str = r"C:\Program Files\REAPER (x64)\Plugins";
/// Шрифт, который REAPER подключает сам.
const BUNDLED: &str = "Inter";
/// Шрифт из той же папки, о котором программа не знает: годится только файлом.
const LOOSE_FILE: &str = "Reavura.otf";
const MISSING: &str = "Такого шрифта нет 1234";

/// Кнопка с буквой, написанной шрифтом темы с таким названием.
fn letter(face: &str, files: &[(&str, Vec<u8>)]) -> RgbaImage {
    let mut project = Project::starter();
    for font in &mut project.fonts {
        font.face = face.to_owned();
    }
    for (name, bytes) in files {
        let file = FontFile::new(bytes.clone());
        project.font_files.insert((*name).to_owned(), file);
    }
    let picture = Picture {
        glyph: Some(Glyph::Text("M".to_owned())),
        ..Picture::default()
    };
    project.art.images.insert(BUTTON.to_owned(), picture);
    let plan = Plan::new(&project);
    let slot = plan.slots().iter().find(|slot| slot.image == BUTTON);
    let sprite = plan.sprite(slot.expect("кнопка в шаблоне есть"), Scale::Double);
    sprite.expect("кнопка рисуется").image
}

fn has_reaper() -> bool {
    Path::new(REAPER).join(LOOSE_FILE).exists()
}

#[test]
fn a_font_shipped_with_reaper_is_used_for_letters() {
    if !has_reaper() {
        return;
    }
    // Сравнение без печати картинок: в отчёте они заняли бы сотни тысяч знаков.
    assert!(
        letter(BUNDLED, &[]) != letter(MISSING, &[]),
        "шрифт REAPER не найден"
    );
}

#[test]
fn a_font_file_of_the_project_is_used_for_letters() {
    if !has_reaper() {
        return;
    }
    let bytes = fs::read(Path::new(REAPER).join(LOOSE_FILE)).unwrap();
    let face = face_name(&bytes).expect("файл шрифта читается");
    let without = letter(&face, &[]);
    assert!(without == letter(MISSING, &[]), "без файла шрифта нет");
    assert!(
        letter(&face, &[(&face, bytes)]) != without,
        "файл шрифта не учтён"
    );
}

#[test]
fn plans_with_different_font_files_differ() {
    let project = Project::starter();
    let mut other = project.clone();
    let file = FontFile::new(vec![1, 2, 3]);
    other.font_files.insert("Свой".to_owned(), file);
    assert!(Plan::new(&project) != Plan::new(&other));
}
