//! Шрифты компьютера под теми именами, по которым их находит REAPER.
//!
//! REAPER просит шрифт у системы по старому имени семейства: у каждой толщины
//! оно своё — «Segoe UI Semibold», а не «Segoe UI» с весом 600.

use std::collections::BTreeMap;

use resvg::usvg::fontdb::Database;
use ttf_parser::{Face, Language, name_id};

/// Имя семейства шрифта из файла. `None` — это не шрифт.
pub fn face_name(file: &[u8]) -> Option<String> {
    family(file, 0)
}

fn family(data: &[u8], index: u32) -> Option<String> {
    let face = Face::parse(data, index).ok()?;
    let names = face.names();
    let own = names
        .into_iter()
        .filter(|name| name.name_id == name_id::FAMILY);
    let mut known = own.filter_map(|name| Some((name.language(), name.to_string()?)));
    let first = known.next()?;
    // Английское имя понимает любая система.
    let english = known.find(|(language, _)| *language == Language::English_UnitedStates);
    let is_english = first.0 == Language::English_UnitedStates;
    let (_, text) = if is_english {
        first
    } else {
        english.unwrap_or(first)
    };
    Some(text)
}

/// Названия шрифтов, установленных на компьютере, по алфавиту. Список читается
/// заново при каждом вызове: шрифт могли только что установить.
pub fn font_faces() -> Vec<String> {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    let names = fonts.faces().filter_map(|face| {
        let name = fonts.with_face_data(face.id, family)??;
        Some((name.to_lowercase(), name))
    });
    let names: BTreeMap<String, String> = names.collect();
    names.into_values().collect()
}
