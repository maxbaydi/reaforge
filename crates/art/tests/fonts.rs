//! Имена шрифтов: такие, по каким их находит REAPER.
#![cfg(windows)]

use std::fs;

use art::{face_name, font_faces};

const FOLDER: &str = r"C:\Windows\Fonts";

fn name_of(file: &str) -> Option<String> {
    face_name(&fs::read(format!(r"{FOLDER}\{file}")).unwrap())
}

#[test]
fn a_font_file_tells_its_name() {
    assert_eq!(name_of("georgia.ttf").as_deref(), Some("Georgia"));
    assert_eq!(name_of("arial.ttf").as_deref(), Some("Arial"));
}

#[test]
fn each_weight_of_a_family_has_its_own_name() {
    // REAPER ищет шрифт по этому имени: «Segoe UI» с весом 600 он не найдёт.
    assert_eq!(name_of("seguisb.ttf").as_deref(), Some("Segoe UI Semibold"));
    assert_eq!(name_of("segoeuil.ttf").as_deref(), Some("Segoe UI Light"));
    assert_eq!(name_of("segoeui.ttf").as_deref(), Some("Segoe UI"));
}

#[test]
fn other_files_are_not_fonts() {
    assert_eq!(face_name(b"<svg/>"), None);
    assert_eq!(face_name(&[]), None);
}

#[test]
fn installed_fonts_are_listed_once_by_alphabet() {
    let faces = font_faces();
    for known in ["Arial", "Georgia", "Segoe UI", "Segoe UI Semibold"] {
        assert!(faces.contains(&known.to_owned()), "нет «{known}»");
    }
    let mut sorted = faces.clone();
    sorted.sort_by_key(|face| face.to_lowercase());
    sorted.dedup();
    assert_eq!(faces, sorted);
}
