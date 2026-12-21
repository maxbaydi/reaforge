//! Имена программы, заменённые номерами: расчёт обращается к ним как к индексам.

use std::collections::HashMap;

pub(crate) type NameId = u32;

#[derive(Debug, Default)]
pub(crate) struct Names {
    ids: HashMap<String, NameId>,
    list: Vec<String>,
}

impl Names {
    pub fn intern(&mut self, name: &str) -> NameId {
        if let Some(id) = self.ids.get(name) {
            return *id;
        }
        let id = NameId::try_from(self.list.len()).expect("имён меньше четырёх миллиардов");
        self.ids.insert(name.to_owned(), id);
        self.list.push(name.to_owned());
        id
    }

    pub fn find(&self, name: &str) -> Option<NameId> {
        self.ids.get(name).copied()
    }

    pub fn text(&self, id: NameId) -> &str {
        &self.list[id as usize]
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Номера имён, которые начинаются с `prefix`.
    pub fn with_prefix(&self, prefix: &str) -> Vec<NameId> {
        (0..)
            .zip(&self.list)
            .filter(|(_, name)| name.starts_with(prefix))
            .map(|(id, _)| id)
            .collect()
    }
}
