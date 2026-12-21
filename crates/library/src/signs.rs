//! Наборы иконок: один рисунок на каждый знак темы.

use std::collections::BTreeMap;

use project::{Art, Credit, File, Icon};
use serde::{Deserialize, Serialize};

const TABLE: &str = include_str!("../assets/signs.txt");

/// Набор каталога, для которого известно, какая иконка какому знаку подходит.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignSet {
    /// Имя набора в каталоге.
    pub id: &'static str,
    pub title: &'static str,
    /// Столбец таблицы.
    column: usize,
}

pub const SIGN_SETS: [SignSet; 4] = [
    SignSet {
        id: "lucide",
        title: "Lucide",
        column: 0,
    },
    SignSet {
        id: "tabler",
        title: "Tabler",
        column: 1,
    },
    SignSet {
        id: "ph",
        title: "Phosphor",
        column: 2,
    },
    SignSet {
        id: "material-symbols",
        title: "Material Symbols",
        column: 3,
    },
];

impl SignSet {
    /// Знаки темы и имена иконок для них.
    pub fn names(&self) -> impl Iterator<Item = (Icon, &'static str)> {
        let column = self.column;
        let rows = TABLE.lines().filter(|line| !line.starts_with('#'));
        rows.filter_map(move |line| {
            let mut cells = line.split(" | ");
            let icon = Icon::from_name(cells.next()?)?;
            Some((icon, cells.nth(column)?))
        })
    }
}

/// Скачанный набор: хранится в библиотеке и работает без сети.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Signs {
    /// Имя набора; под ним в проекте записаны его рисунки и автор.
    pub set: String,
    pub credit: Credit,
    pub files: BTreeMap<Icon, File>,
}

impl Signs {
    /// Заменяет знаки темы этим набором.
    pub fn put(&self, art: &mut Art) {
        art.clear_signs();
        for (icon, file) in &self.files {
            let name = format!("{}/signs/{}.svg", self.set, icon.name());
            art.files.insert(name.clone(), file.clone());
            art.signs.insert(*icon, name);
        }
        art.credits.insert(self.set.clone(), self.credit.clone());
    }
}
