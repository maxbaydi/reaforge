//! Лицензии чужих библиотек, которые попали в программу.
//!
//! Они требуют прикладывать к программе свой текст. Список берётся из сведений
//! cargo, поэтому новая библиотека попадает в него сама.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::Outcome;

/// Так начинаются имена файлов с условиями.
const NAMES: [&str; 5] = ["license", "licence", "copying", "notice", "unlicense"];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Library {
    pub name: String,
    pub version: String,
    /// Название лицензии, как его указал автор.
    pub license: String,
    pub link: String,
    /// Тексты из папки библиотеки.
    pub texts: Vec<String>,
}

/// Чужие библиотеки внутри программы по сведениям `cargo metadata`. Те, что
/// нужны только сборке и тестам, в программу не попадают.
pub fn libraries(metadata: &Value, program: &str) -> Outcome<Vec<Library>> {
    let packages: BTreeMap<&str, &Value> = list(metadata, "/packages")
        .map(|package| (text(package, "id"), package))
        .collect();
    let nodes: BTreeMap<&str, &Value> = list(metadata, "/resolve/nodes")
        .map(|node| (text(node, "id"), node))
        .collect();
    let mut programs = packages.values();
    let root = programs
        .find(|package| text(package, "name") == program)
        .ok_or_else(|| format!("в проекте нет программы {program}"))?;

    let mut seen = BTreeSet::new();
    let mut queue = vec![text(root, "id")];
    while let Some(id) = queue.pop() {
        if !seen.insert(id) {
            continue;
        }
        let node = nodes
            .get(id)
            .ok_or_else(|| format!("нет сведений о {id}"))?;
        let shipped = list(node, "/deps")
            .filter(|dependency| list(dependency, "/dep_kinds").any(|kind| kind["kind"].is_null()));
        queue.extend(shipped.map(|dependency| text(dependency, "pkg")));
    }
    let foreign = seen.into_iter().filter_map(|id| packages.get(id));
    let foreign = foreign.filter(|package| !package["source"].is_null());
    let mut found = foreign
        .map(|package| library(package))
        .collect::<Outcome<Vec<_>>>()?;
    found.sort();
    Ok(found)
}

fn list<'a>(value: &'a Value, path: &str) -> impl Iterator<Item = &'a Value> + use<'a> {
    value
        .pointer(path)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn library(package: &Value) -> Outcome<Library> {
    let name = text(package, "name");
    let folder = Path::new(text(package, "manifest_path")).parent();
    let folder = folder.ok_or_else(|| format!("неизвестно, где лежит {name}"))?;
    let texts = texts(folder)?;
    let license = match (text(package, "license"), texts.is_empty()) {
        ("", true) => return Err(format!("у {name} не указана лицензия").into()),
        ("", false) => "текст ниже",
        (license, _) => license,
    };
    Ok(Library {
        name: name.to_owned(),
        version: text(package, "version").to_owned(),
        license: license.to_owned(),
        link: text(package, "repository").to_owned(),
        texts,
    })
}

fn texts(folder: &Path) -> Outcome<Vec<String>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let is_license = NAMES.iter().any(|known| name.starts_with(known));
        if is_license && entry.file_type()?.is_file() {
            paths.push(entry.path());
        }
    }
    paths.sort();
    let read = |path| Ok(String::from_utf8_lossy(&fs::read(path)?).replace("\r\n", "\n"));
    paths.into_iter().map(read).collect()
}

/// Файл с условиями: каждый текст один раз, перед ним — чей он.
pub fn notices(libraries: &[Library]) -> String {
    let mut owners: BTreeMap<&str, Vec<&Library>> = BTreeMap::new();
    let mut bare = Vec::new();
    for library in libraries {
        for text in &library.texts {
            owners.entry(text.trim()).or_default().push(library);
        }
        if library.texts.is_empty() {
            bare.push(library);
        }
    }
    let title = |library: &Library| {
        let Library {
            name,
            version,
            license,
            link,
            ..
        } = library;
        format!("{name} {version} — {license}\n{link}\n")
    };
    let mut parts: Vec<String> = owners
        .into_iter()
        .map(|(text, owners)| {
            let titles: String = owners.into_iter().map(title).collect();
            format!("{titles}\n{text}\n")
        })
        .collect();
    parts.sort();
    if !bare.is_empty() {
        parts.push(bare.into_iter().map(title).collect());
    }
    let line = format!("\n{}\n\n", "=".repeat(78));
    parts.join(&line)
}
