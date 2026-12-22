//! Готовые темы — шаблон, «Атриум» и «Студия» — на языке пользователя.
//!
//! Имена групп, макетов, видов и параметров видны в окне, а макеты и параметры —
//! ещё и в самом REAPER, поэтому они переводятся сразу.

use std::convert::identity;

use project::Project;

use crate::text::t;

const ENGLISH: [(&str, &str); 29] = [
    ("Без рамки", "Borderless"),
    ("Громкость", "Volume row"),
    ("Запись", "Recording row"),
    ("Значение", "Value"),
    ("Индикатор", "Meter"),
    ("Клип", "Clip"),
    ("Кнопка", "Button"),
    ("Кнопки", "Buttons"),
    ("Компактный", "Compact"),
    (
        "Красить панели в цвет трека",
        "Tint panels with the track color",
    ),
    ("Лента", "Strip"),
    ("Маршрут", "Routing row"),
    ("Название", "Title row"),
    ("Панель", "Panel"),
    ("Панорама", "Pan row"),
    ("Ползунок", "Slider"),
    ("Полоса", "Channel strip"),
    ("Прочее", "Other"),
    ("Ручка", "Knob"),
    ("Строка", "Row"),
    ("Строки", "Rows"),
    ("Темп", "Tempo row"),
    ("Тонкий фейдер", "Thin fader"),
    ("Транспорт", "Transport"),
    ("Тулбар", "Toolbar"),
    ("Узкий", "Narrow"),
    ("Уровень", "Level row"),
    ("Фейдер", "Fader"),
    ("Экран", "Display"),
];
/// Имена самих тем.
const STARTER: &str = "New theme";
const SHOWCASE: &str = "Atrium";
const STUDIO: &str = "Studio";

pub fn starter() -> Project {
    let project = Project::starter();
    t::<fn(Project) -> Project>(identity, |project| english(project, STARTER))(project)
}

pub fn showcase() -> Project {
    let project = library::showcase();
    t::<fn(Project) -> Project>(identity, |project| english(project, SHOWCASE))(project)
}

pub fn studio() -> Project {
    let project = library::studio();
    t::<fn(Project) -> Project>(identity, |project| english(project, STUDIO))(project)
}

fn english(mut project: Project, name: &str) -> Project {
    name.clone_into(&mut project.name);
    for (russian, english) in ENGLISH {
        editing::rename_skin(&mut project, russian, english);
        for parameter in &mut project.parameters {
            if parameter.title == russian {
                english.clone_into(&mut parameter.title);
            }
        }
        for design in project.panels.values_mut() {
            editing::rename_group(design, russian, english);
            editing::rename_layout(design, russian, english);
        }
    }
    project
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_themes_are_the_same_without_russian_names() {
        check(Project::starter());
        check(library::showcase());
        check(library::studio());
    }

    fn check(russian: Project) {
        let english = english(russian.clone(), "Theme");
        let text = english.to_json();
        let left: String = text.chars().filter(|c| ('а'..='я').contains(c)).collect();
        assert_eq!(left, "");
        assert_eq!(english.problems(), []);
        for (panel, design) in &russian.panels {
            let count = |project: &Project| {
                let design = &project.panels[panel];
                (
                    design.elements.len(),
                    design.groups.len(),
                    design.layouts.len(),
                )
            };
            assert_eq!(count(&english), count(&russian), "{panel:?}");
            assert!(!design.elements.is_empty());
        }
    }
}
