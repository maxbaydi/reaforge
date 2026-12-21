//! Отмена и повтор: снимки проекта по шагам.

use crate::Project;

#[derive(Clone, Debug)]
pub struct History {
    past: Vec<Project>,
    present: Project,
    future: Vec<Project>,
    saved: Project,
    /// Действие, которое ещё продолжается: его правки сливаются в один шаг.
    running: Option<String>,
}

impl History {
    /// Сколько шагов можно отменить.
    pub const LIMIT: usize = 200;

    pub fn new(project: Project) -> Self {
        Self {
            past: Vec::new(),
            saved: project.clone(),
            present: project,
            future: Vec::new(),
            running: None,
        }
    }

    pub fn project(&self) -> &Project {
        &self.present
    }

    /// Правка проекта. Подряд идущие правки с одним `action` — это один шаг,
    /// пока действие не закончат через [`finish`](Self::finish).
    pub fn edit(&mut self, action: &str, change: impl FnOnce(&mut Project)) {
        let continues = self.running.as_deref() == Some(action);
        if !continues {
            self.finish();
        }
        let mut next = self.present.clone();
        change(&mut next);
        if next == self.present {
            return;
        }
        let previous = std::mem::replace(&mut self.present, next);
        if !continues {
            if self.past.len() == Self::LIMIT {
                self.past.remove(0);
            }
            self.past.push(previous);
            self.running = Some(action.to_owned());
        }
        self.future.clear();
    }

    /// Действие закончено: следующая правка начнёт новый шаг.
    pub fn finish(&mut self) {
        let returned = self.past.last() == Some(&self.present);
        if self.running.take().is_some() && returned {
            self.past.pop();
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Возвращает `false`, если отменять нечего.
    pub fn undo(&mut self) -> bool {
        self.finish();
        let Some(previous) = self.past.pop() else {
            return false;
        };
        let undone = std::mem::replace(&mut self.present, previous);
        self.future.push(undone);
        true
    }

    /// Возвращает `false`, если повторять нечего.
    pub fn redo(&mut self) -> bool {
        self.finish();
        let Some(next) = self.future.pop() else {
            return false;
        };
        let undone = std::mem::replace(&mut self.present, next);
        self.past.push(undone);
        true
    }

    /// Есть ли правки, которых нет в файле.
    pub fn is_modified(&self) -> bool {
        self.present != self.saved
    }

    pub fn mark_saved(&mut self) {
        self.saved = self.present.clone();
    }
}
