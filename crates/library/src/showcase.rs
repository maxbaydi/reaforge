//! Готовые темы: что получается, если поработать в редакторе.

use project::Project;

/// Собрана из стартового шаблона только в окне редактора: шаги записаны в
/// `apps/editor/e2e/atrium.mjs`.
const ATRIUM: &str = include_str!("../assets/atrium.reaforge.json");
/// Собрана так же, по `apps/editor/e2e/studio.mjs`; иконки и движки фейдеров
/// нарисованы для неё и лежат в `apps/editor/e2e/studio/`.
const STUDIO: &str = include_str!("../assets/studio.reaforge.json");

/// «Атриум»: в нём нет ни одного рисунка из файла.
pub fn showcase() -> Project {
    Project::from_json(ATRIUM).expect("показательная тема проверена тестами")
}

/// «Студия»: плоская тема со своими иконками.
pub fn studio() -> Project {
    Project::from_json(STUDIO).expect("тема «Студия» проверена тестами")
}
