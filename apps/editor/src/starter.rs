//! Готовые темы — шаблон, «Атриум», «Студия» и «Куб» — на языке пользователя.
//!
//! Имена групп, макетов, видов и параметров видны в окне, а макеты и параметры —
//! ещё и в самом REAPER, поэтому они переводятся сразу.

use std::convert::identity;

use project::Project;

use crate::text::t;

const ENGLISH: [(&str, &str); 59] = [
    ("Без рамки", "Borderless"),
    ("Белая клавиша", "White key"),
    ("Блок: слева сверху", "Block: top left"),
    ("Блок: слева снизу", "Block: bottom left"),
    ("Блок: снизу", "Block: bottom"),
    ("Блок: справа сверху", "Block: top right"),
    ("Блок: справа снизу", "Block: bottom right"),
    ("Вкладка", "Tab"),
    ("Вход", "Input row"),
    ("Громкость", "Volume row"),
    ("Запись", "Recording row"),
    ("Значение", "Value"),
    ("Значки", "Icons"),
    ("Индикатор", "Meter"),
    ("Клип", "Clip"),
    ("Кнопка", "Button"),
    ("Кнопка в середине", "Middle button"),
    ("Кнопка с буквой", "Letter button"),
    ("Кнопка слева", "Left button"),
    ("Кнопка справа", "Right button"),
    ("Кнопки", "Buttons"),
    ("Компактный", "Compact"),
    (
        "Красить панели в цвет трека",
        "Tint panels with the track color",
    ),
    ("Лента", "Strip"),
    ("Маршрут", "Routing row"),
    ("Маршруты", "Routes"),
    ("Метка", "Mark"),
    ("Мьют и соло", "Mute and solo"),
    ("Название", "Title row"),
    ("Ниже", "Below"),
    ("Номер", "Number row"),
    ("Открытая вкладка", "Open tab"),
    ("Панель", "Panel"),
    ("Панорама", "Pan row"),
    ("Поле", "Field"),
    ("Поле панорамы", "Pan field"),
    ("Ползунок", "Slider"),
    ("Полоса", "Channel strip"),
    ("Полоса громкости", "Volume bar"),
    ("Поля", "Fields"),
    ("Прокрутка", "Scrollbar"),
    ("Прочее", "Other"),
    ("Ручка", "Knob"),
    ("Строка", "Row"),
    ("Строки", "Rows"),
    ("Темп", "Tempo row"),
    ("Тонкий фейдер", "Thin fader"),
    ("Транспорт", "Transport"),
    ("Трек", "Track"),
    ("Тулбар", "Toolbar"),
    ("Тёмная кнопка", "Dark button"),
    ("Узкий", "Narrow"),
    ("Уровень", "Level row"),
    ("Фаза и эффекты", "Phase and effects"),
    ("Фейдер", "Fader"),
    ("Фейдер микшера", "Mixer fader"),
    ("Фон тулбара", "Toolbar background"),
    ("Чёрная клавиша", "Black key"),
    ("Экран", "Display"),
];
/// Имена самих тем.
const STARTER: &str = "New theme";
const SHOWCASE: &str = "Atrium";
const STUDIO: &str = "Studio";
const CUBE: &str = "Cube";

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

pub fn cube() -> Project {
    let project = library::cube();
    t::<fn(Project) -> Project>(identity, |project| english(project, CUBE))(project)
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
        check(library::cube());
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
