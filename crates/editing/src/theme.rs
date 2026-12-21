//! Шрифты и параметры темы.

use catalog::Property;
use project::{Condition, MAX_FONTS, Parameter, Project, Style, Value};

use crate::layouts::each_style;

const PARAMETER: &str = "option_";

/// Добавляет шрифт — копию последнего. Больше, чем позволяет REAPER, их не
/// станет.
pub fn add_font(project: &mut Project) {
    if let Some(last) = project.fonts.last().cloned()
        && project.fonts.len() < MAX_FONTS
    {
        project.fonts.push(last);
    }
}

/// Убирает шрифт с этим номером от нуля. Надписи, которые им набраны, получают
/// первый; последний шрифт остаётся.
pub fn remove_font(project: &mut Project, index: usize) {
    if project.fonts.len() < 2 || index >= project.fonts.len() {
        return;
    }
    project.fonts.remove(index);
    // В проекте шрифты пронумерованы от единицы.
    let removed = index + 1;
    let renumber = |value: &mut Value| {
        if let Value::Number(number) = value {
            let known = *number as usize;
            if known == removed {
                *number = 1.0;
            } else if known > removed {
                *number -= 1.0;
            }
        }
    };
    each_theme_style(project, |style| {
        let own = style.rules.iter_mut().map(|rule| &mut rule.set);
        for props in own.chain([&mut style.props]) {
            props.get_mut(&Property::Font).map(renumber);
        }
    });
}

/// Добавляет переключатель и возвращает его имя.
pub fn add_parameter(project: &mut Project, title: &str) -> String {
    let is_free = |id: &String| project.parameters.iter().all(|known| known.id != *id);
    let ids = (1..).map(|number| format!("{PARAMETER}{number}"));
    let id = ids.into_iter().find(is_free).unwrap_or_default();
    project.parameters.push(Parameter {
        id: id.clone(),
        title: title.to_owned(),
        default: 0,
        min: 0,
        max: 1,
    });
    id
}

/// Меняет имя параметра везде, где он назван. `false` — такое имя не подходит.
pub fn rename_parameter(project: &mut Project, old: &str, new: &str) -> bool {
    let is_taken = project.parameters.iter().any(|known| known.id == new);
    let known = project.parameters.iter_mut().find(|known| known.id == old);
    let Some(known) = known.filter(|_| !is_taken) else {
        return false;
    };
    let renamed = Parameter {
        id: new.to_owned(),
        ..known.clone()
    };
    if !renamed.is_valid() {
        return false;
    }
    *known = renamed;
    each_theme_style(project, |style| {
        for condition in style.rules.iter_mut().flat_map(|rule| &mut rule.when) {
            if let Condition::Parameter(id, ..) = condition
                && id == old
            {
                new.clone_into(id);
            }
        }
    });
    true
}

/// Убирает параметр. Тема остаётся такой, какой была при его начальном
/// значении.
pub fn remove_parameter(project: &mut Project, id: &str) {
    let known = project.parameters.iter().position(|known| known.id == id);
    let Some(known) = known else { return };
    let default = project.parameters.remove(known).default as f32;
    // `None` — условие про другое.
    let holds = |condition: &Condition| match condition {
        Condition::Parameter(name, operator, value) if name == id => {
            Some(operator.holds(default, *value as f32))
        }
        _ => None,
    };
    each_theme_style(project, |style| {
        style
            .rules
            .retain(|rule| rule.when.iter().all(|when| holds(when) != Some(false)));
        for rule in &mut style.rules {
            rule.when.retain(|when| holds(when).is_none());
        }
    });
}

fn each_theme_style(project: &mut Project, mut change: impl FnMut(&mut Style)) {
    for design in project.panels.values_mut() {
        each_style(design, &mut change);
    }
}
