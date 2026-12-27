//! Сборка проекта в файлы темы REAPER.
//!
//! Проект превращается в `rtconfig.txt` на языке WALTER и `.ReaperTheme` с
//! цветами и шрифтами. Предпросмотр берёт раскладку отсюда же, поэтому рисует
//! ровно то, что получит REAPER.

mod cover;
mod extra;
mod group;
mod marks;
mod panel;
mod text;
mod theme;

use catalog::Panel;
use project::{Problem, Project, Scale};

pub use marks::Mark;
pub use theme::Theme;

/// Сборщик темы. Создаётся только из проекта без ошибок.
#[derive(Clone, Copy, Debug)]
pub struct Compiler<'a> {
    project: &'a Project,
}

impl<'a> Compiler<'a> {
    /// Проверяет проект; если он не соберётся — возвращает все причины.
    pub fn new(project: &'a Project) -> Result<Self, Vec<Problem>> {
        let problems = project.problems();
        if problems.is_empty() {
            Ok(Self { project })
        } else {
            Err(problems)
        }
    }

    /// Вся тема: все панели, макеты и масштабы.
    pub fn theme(&self) -> Theme {
        theme::build(self.project)
    }

    /// Раскладка одной панели для выбранного макета и масштаба, без обёртки
    /// `Layout`. `None` — основной вид.
    pub fn panel(&self, panel: Panel, layout: Option<&str>, scale: Scale) -> String {
        match self.project.panels.get(&panel) {
            Some(design) => panel::source(self.project, design, panel, layout, scale),
            None => String::new(),
        }
    }

    /// Цифры шкалы, которые тема ставит рядом с индикаторами панели. В
    /// раскладке [`Self::panel`] у каждой есть своё место.
    pub fn marks(&self, panel: Panel) -> Vec<Mark> {
        let design = self.project.panels.get(&panel);
        design.map_or_else(Vec::new, |design| marks::marks(self.project, panel, design))
    }
}
