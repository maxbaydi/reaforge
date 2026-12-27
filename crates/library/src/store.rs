//! Встроенные и свои заготовки.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use project::{Palette, Shape};
use serde::{Deserialize, Serialize};

use crate::Signs;

const PALETTES: &str = include_str!("../assets/palettes.json");
const LOOKS: &str = include_str!("../assets/looks.json");
const EXTENSION: &str = "json";

/// Часть оформления, которую можно перенести в другую тему.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    Palette(Palette),
    Skin(Shape),
    Signs(Signs),
}

impl Part {
    /// Род заготовки: в пределах рода имена не повторяются.
    fn kind(&self) -> &'static str {
        match self {
            Self::Palette(_) => "palette",
            Self::Skin(Shape::Button(_)) => "skin-button",
            Self::Skin(Shape::Fader(_)) => "skin-fader",
            Self::Skin(Shape::Knob(_)) => "skin-knob",
            Self::Skin(Shape::Meter(_)) => "skin-meter",
            Self::Skin(Shape::Row(_)) => "skin-row",
            Self::Skin(Shape::Plate(_)) => "skin-plate",
            Self::Skin(Shape::Item(_)) => "skin-item",
            Self::Skin(Shape::Scroll(_)) => "skin-scroll",
            Self::Signs(_) => "signs",
        }
    }
}

/// Заготовка с именем по-русски и по-английски. У своих оба имени одинаковы.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub names: (String, String),
    #[serde(flatten)]
    pub part: Part,
    /// Файл своей заготовки.
    #[serde(skip)]
    file: Option<PathBuf>,
}

impl Item {
    pub fn is_own(&self) -> bool {
        self.file.is_some()
    }
}

/// Заготовки программы и папка со своими.
#[derive(Clone, Debug)]
pub struct Library {
    folder: PathBuf,
}

impl Library {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Встроенные заготовки, за ними свои — по родам и именам.
    pub fn items(&self) -> Vec<Item> {
        let mut items = [PALETTES, LOOKS].map(builtin).concat();
        let files = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        // Повреждённый файл не должен закрывать доступ к остальным.
        let mut own: Vec<Item> = files.filter_map(|file| read(&file.path())).collect();
        own.sort_by_cached_key(|item| (item.part.kind(), item.names.0.to_lowercase()));
        items.append(&mut own);
        items
    }

    /// Сохраняет свою заготовку. Прежняя с тем же именем и родом заменяется.
    pub fn save(&self, name: &str, part: Part) -> io::Result<()> {
        let file = self.file(name, &part);
        let item = Item {
            names: (name.to_owned(), name.to_owned()),
            part,
            file: None,
        };
        let text = serde_json::to_string_pretty(&item)?;
        fs::create_dir_all(&self.folder)?;
        fs::write(file, text)
    }

    /// Удаляет свою заготовку. Темы, где она уже применена, не меняются.
    pub fn remove(&self, item: &Item) -> io::Result<()> {
        item.file.as_ref().map_or(Ok(()), fs::remove_file)
    }

    /// Имя заготовки может не подойти файлу, поэтому берётся его код.
    fn file(&self, name: &str, part: &Part) -> PathBuf {
        let code = theme_io::image_folder(&format!("…{name}"));
        let name = format!("{}-{code}.{EXTENSION}", part.kind());
        self.folder.join(name)
    }
}

fn builtin(text: &str) -> Vec<Item> {
    serde_json::from_str(text).expect("заготовки входят в программу и проверены тестом")
}

fn read(path: &Path) -> Option<Item> {
    let text = fs::read_to_string(path).ok()?;
    let mut item: Item = serde_json::from_str(&text).ok()?;
    item.file = Some(path.to_path_buf());
    Some(item)
}
