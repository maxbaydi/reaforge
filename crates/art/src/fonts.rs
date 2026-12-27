//! Шрифты компьютера под теми именами, по которым их находит REAPER.
//!
//! REAPER просит шрифт у системы по старому имени семейства: у каждой толщины
//! оно своё — «Segoe UI Semibold», а не «Segoe UI» с весом 600.

use std::collections::BTreeMap;
use std::path::PathBuf;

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
/// Шрифты, которые REAPER носит с собой и подключает сам: тема может на них
/// рассчитывать, даже если в системе их нет. Название и файл.
pub const BUNDLED_FONTS: [(&str, &str); 2] = [
    ("Inter", "Inter-Regular.ttf"),
    ("Inter Medium", "Inter-Medium.ttf"),
];
/// Где REAPER держит свои шрифты, считая от папок программ.
const REAPER_FOLDERS: [&str; 2] = ["REAPER (x64)/Plugins", "REAPER/Plugins"];
/// Переменные с папками программ Windows.
const PROGRAM_FOLDERS: [&str; 3] = ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"];

/// Имена шрифтов сравниваются без учёта регистра.
pub fn same_face(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Папки, в которых могут лежать шрифты REAPER на этом компьютере.
pub fn reaper_font_folders() -> Vec<PathBuf> {
    let roots = PROGRAM_FOLDERS.iter().filter_map(std::env::var_os);
    let roots: Vec<PathBuf> = roots.map(PathBuf::from).collect();
    let folders = roots
        .iter()
        .flat_map(|root| REAPER_FOLDERS.map(|folder| root.join(folder)));
    folders.collect()
}

/// Шрифты REAPER из первой папки, где они нашлись: название и содержимое файла.
pub fn bundled_fonts(folders: &[PathBuf]) -> BTreeMap<String, Vec<u8>> {
    let read = |folder: &PathBuf| -> BTreeMap<String, Vec<u8>> {
        let files = BUNDLED_FONTS.iter().filter_map(|(face, file)| {
            let bytes = std::fs::read(folder.join(file)).ok()?;
            // Чужой файл под знакомым именем шрифтом REAPER не считается.
            face_name(&bytes).filter(|name| same_face(name, face))?;
            Some(((*face).to_owned(), bytes))
        });
        files.collect()
    };
    let mut found = folders.iter().map(read);
    found.find(|fonts| !fonts.is_empty()).unwrap_or_default()
}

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
