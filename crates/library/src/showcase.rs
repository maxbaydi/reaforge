//! Показательная тема: что получается, если поработать в редакторе.

use project::Project;

/// Собрана из стартового шаблона только в окне редактора: шаги записаны в
/// `apps/editor/e2e/atrium.mjs`.
const ATRIUM: &str = include_str!("../assets/atrium.reaforge.json");

pub fn showcase() -> Project {
    Project::from_json(ATRIUM).expect("показательная тема проверена тестами")
}
