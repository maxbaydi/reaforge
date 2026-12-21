//! Где элементы и группы видны сейчас.

use std::collections::BTreeMap;

use project::Design;
use walter::Area;

/// Места в пикселях при 100 %. Скрытых элементов здесь нет.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Areas(BTreeMap<String, Area>);

impl Areas {
    /// Место группы — прямоугольник вокруг её видимых элементов.
    pub fn new(design: &Design, elements: impl IntoIterator<Item = (String, Area)>) -> Self {
        let mut areas = Self(elements.into_iter().collect());
        // Вложенная группа может стоять в списке позже внешней: за каждый проход
        // место получает хотя бы один уровень.
        for _ in &design.groups {
            let mut found = Vec::new();
            for group in &design.groups {
                let area = areas.around(group.items.iter().map(String::as_str));
                if let Some(area) = area.filter(|area| areas.0.get(&group.id) != Some(area)) {
                    found.push((group.id.clone(), area));
                }
            }
            if found.is_empty() {
                break;
            }
            areas.0.extend(found);
        }
        areas
    }

    pub fn get(&self, id: &str) -> Option<Area> {
        self.0.get(id).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, Area)> {
        self.0.iter().map(|(id, area)| (id.as_str(), *area))
    }

    /// Прямоугольник вокруг названных элементов.
    pub fn around<'a>(&self, ids: impl IntoIterator<Item = &'a str>) -> Option<Area> {
        let areas = ids.into_iter().filter_map(|id| self.get(id));
        areas.reduce(|a, b| Area {
            left: a.left.min(b.left),
            top: a.top.min(b.top),
            right: a.right.max(b.right),
            bottom: a.bottom.max(b.bottom),
        })
    }
}
