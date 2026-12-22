//! Шрифты этого компьютера: установленные в системе и те, что REAPER носит с
//! собой, — и стили, которые показывают на холсте шрифты из файлов.

use std::collections::BTreeMap;
use std::path::PathBuf;

use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::use_wry_event_handler;
use dioxus::prelude::*;
use project::FontFile;

use crate::editor::Editor;

/// Шрифты, которые REAPER носит с собой и подключает сам: тема может на них
/// рассчитывать, даже если в системе их нет.
const BUNDLED: [(&str, &str); 2] = [
    ("Inter", "Inter-Regular.ttf"),
    ("Inter Medium", "Inter-Medium.ttf"),
];
/// Где REAPER держит свои шрифты, считая от папок программ.
const REAPER_FOLDERS: [&str; 2] = ["REAPER (x64)/Plugins", "REAPER/Plugins"];
/// Переменные с папками программ Windows.
const PROGRAM_FOLDERS: [&str; 3] = ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"];

/// Папки, в которых могут лежать шрифты REAPER на этом компьютере.
fn reaper_folders() -> Vec<PathBuf> {
    let roots = PROGRAM_FOLDERS.iter().filter_map(std::env::var_os);
    let roots: Vec<PathBuf> = roots.map(PathBuf::from).collect();
    let folders = roots
        .iter()
        .flat_map(|root| REAPER_FOLDERS.map(|folder| root.join(folder)));
    folders.collect()
}

/// Шрифты REAPER из первой папки, где они нашлись.
fn bundled_in(folders: &[PathBuf]) -> BTreeMap<String, FontFile> {
    let read = |folder: &PathBuf| -> BTreeMap<String, FontFile> {
        let files = BUNDLED.iter().filter_map(|(face, file)| {
            let bytes = std::fs::read(folder.join(file)).ok()?;
            // Чужой файл под знакомым именем шрифтом REAPER не считается.
            art::face_name(&bytes).filter(|name| same(name, face))?;
            Some(((*face).to_owned(), FontFile::new(bytes)))
        });
        files.collect()
    };
    let mut found = folders.iter().map(read);
    found.find(|fonts| !fonts.is_empty()).unwrap_or_default()
}

/// Что известно о шрифтах компьютера: установленные и те, что есть у REAPER.
fn read_fonts() -> (Vec<String>, BTreeMap<String, FontFile>) {
    (art::font_faces(), bundled_in(&reaper_folders()))
}

/// REAPER подключает этот шрифт сам, даже если в системе его нет.
pub fn is_bundled(face: &str) -> bool {
    BUNDLED.iter().any(|(known, _)| same(known, face))
}

/// Имена шрифтов сравниваются без учёта регистра.
pub fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Имя шрифта внутри стиля: кавычки не должны закрыть строку.
pub fn css_name(face: &str) -> String {
    face.replace(['\'', '"', ';', '\\', '\n'], "")
}

/// Стили, которые показывают шрифты из файлов и там, где они не установлены:
/// сначала шрифты проекта, затем шрифты REAPER.
pub fn files_style(
    own: &BTreeMap<String, FontFile>,
    bundled: &BTreeMap<String, FontFile>,
) -> String {
    let files = own
        .iter()
        .chain(bundled.iter().filter(|(face, _)| !own.contains_key(*face)));
    let faces = files.map(|(face, file)| {
        let (face, data) = (css_name(face), file.encoded());
        format!("@font-face{{font-family:'{face}';src:url(data:font/ttf;base64,{data})}}\n")
    });
    faces.collect()
}

/// Следит за шрифтами компьютера: читает их при запуске и когда окно снова на
/// виду, а какого-то шрифта темы не хватало — его могли как раз установить.
pub fn use_fonts(mut editor: Editor) {
    let mut returned = use_signal(|| 0_u32);
    use_wry_event_handler(move |event, _| {
        let is_back = matches!(
            event,
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            }
        );
        if is_back && !missing(editor).is_empty() {
            returned += 1;
        }
    });
    let _reading = use_resource(move || {
        let _ = returned();
        async move {
            let (faces, bundled) = tokio::task::spawn_blocking(read_fonts)
                .await
                .unwrap_or_default();
            editor.faces.set(faces);
            editor.bundled.set(bundled);
        }
    });
}

/// Шрифты темы, которых нет на компьютере. Пока список не прочитан, таких нет.
fn missing(editor: Editor) -> Vec<String> {
    let (faces, bundled) = (editor.faces.peek(), editor.bundled.peek());
    let document = editor.document.peek();
    let mut absent: Vec<String> = Vec::new();
    for font in &document.project().fonts {
        let is_known = faces
            .iter()
            .chain(bundled.keys())
            .any(|known| same(known, &font.face));
        if !faces.is_empty() && !is_known && !absent.contains(&font.face) {
            absent.push(font.face.clone());
        }
    }
    absent
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_file_gets_a_safe_name_in_styles() {
        let files = BTreeMap::from([("My'; Font".to_owned(), FontFile::new(vec![1, 2, 3]))]);
        let style = files_style(&files, &BTreeMap::new());
        assert_eq!(
            style,
            "@font-face{font-family:'My Font';src:url(data:font/ttf;base64,AQID)}\n"
        );
    }

    #[cfg(windows)]
    #[test]
    fn fonts_of_reaper_are_found_in_its_folder() {
        let folder = tempfile::tempdir().unwrap();
        assert!(bundled_in(&[folder.path().to_owned()]).is_empty());
        // Чужой шрифт под именем шрифта REAPER им не становится.
        let other = std::fs::read(r"C:\Windows\Fonts\georgia.ttf").unwrap();
        std::fs::write(folder.path().join("Inter-Regular.ttf"), other).unwrap();
        assert!(bundled_in(&[folder.path().to_owned()]).is_empty());
    }
}
