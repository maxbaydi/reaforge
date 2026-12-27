//! Настройки вида самого REAPER, выбранные для темы.

use catalog::{Change, View, ViewChoice};

use crate::Project;

impl Project {
    /// Значение настройки: выбранное для темы, а без выбора — то, что в REAPER
    /// сразу после установки. Таким макет и показывает окно.
    pub fn view(&self, view: View) -> &'static ViewChoice {
        let chosen = self.reaper.get(&view);
        let chosen = chosen.and_then(|id| view.choice(id));
        chosen.unwrap_or(&view.choices()[0])
    }

    /// Что тема просит поменять в самом REAPER. Настройки без выбора остаются
    /// такими, какие у пользователя.
    pub fn view_changes(&self) -> Vec<Change> {
        let chosen = self.reaper.iter();
        let choices = chosen.filter_map(|(view, id)| view.choice(id));
        choices.flat_map(|choice| choice.changes).copied().collect()
    }
}
