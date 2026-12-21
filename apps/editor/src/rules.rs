//! Правила: когда элемент выглядит иначе.

use catalog::{Flag, Operator};
use dioxus::prelude::*;
use project::{Condition, Rule, Style};

use crate::editor::editor;
use crate::fields::{NumberField, SelectField};
use crate::icon::{self, Icon, IconButton};
use crate::names;
use crate::text::t;

const OPERATORS: [Operator; 6] = [
    Operator::Less,
    Operator::LessEqual,
    Operator::Greater,
    Operator::GreaterEqual,
    Operator::Equal,
    Operator::NotEqual,
];

/// Правка правил элемента.
fn change(id: &str, change: impl FnOnce(&mut Style)) {
    editor().change_design(|design| {
        if let Some(style) = editing::style_mut(design, id) {
            change(style);
        }
    });
}

#[component]
pub fn Rules(id: String, rules: Vec<Rule>) -> Element {
    let editor = editor();
    let mut chosen = editor.rule;
    let view = editor.view.read();
    let document = editor.document.read();
    let project = document.project();
    let add = {
        let id = id.clone();
        move |_| {
            // Условие, которое выполняется сейчас: результат сразу виден.
            let height = editor.view.peek().height;
            let mut added = 0;
            change(&id, |style| {
                let condition = Condition::Height(Operator::LessEqual, height);
                added = editing::add_rule(style, vec![condition]);
            });
            chosen.set(Some(added));
        }
    };
    let count = rules.len();
    let rules = rules.into_iter().map(|rule| {
        let name = title(project, &rule);
        (view.applies(&rule), name, rule)
    });
    let rules: Vec<(bool, String, Rule)> = rules.collect();
    rsx! {
        section { class: "rules",
            h2 { {t("Правила", "Rules")} }
            if rules.is_empty() {
                p { class: "hint",
                    {t(
                        "Правило меняет свойства, когда панель становится ниже, трек выделен и так далее.",
                        "A rule changes properties when the panel gets shorter, the track is selected and so on.",
                    )}
                }
            }
            for (index , (is_active , name , rule)) in rules.into_iter().enumerate() {
                div { key: "{index}", class: "rule",
                    button {
                        class: "name",
                        "aria-pressed": "{chosen() == Some(index)}",
                        "data-active": "{is_active}",
                        title: if is_active { t("Сейчас действует", "In effect now") },
                        onclick: move |_| {
                            let next = (chosen() != Some(index)).then_some(index);
                            chosen.set(next);
                        },
                        "{name}"
                    }
                    if chosen() == Some(index) {
                        RuleEditor { id: id.clone(), index, count, rule }
                    }
                }
            }
            button { class: "add", onclick: add,
                Icon { drawing: icon::ADD }
                {t("Добавить правило", "Add a rule")}
            }
        }
    }
}

fn title(project: &project::Project, rule: &Rule) -> String {
    let conditions = rule.when.iter();
    let conditions: Vec<String> = conditions
        .map(|condition| names::condition(project, condition))
        .collect();
    match conditions.is_empty() {
        true => t("Всегда", "Always").to_owned(),
        false => conditions.join(t(" и ", " and ")),
    }
}

#[component]
fn RuleEditor(id: String, index: usize, count: usize, rule: Rule) -> Element {
    let mut chosen = editor().rule;
    let shift = {
        let id = id.clone();
        move |to: usize| {
            change(&id, |style| style.rules.swap(index, to));
            chosen.set(Some(to));
        }
    };
    let (mut weaker, mut stronger) = (shift.clone(), shift);
    let remove = {
        let id = id.clone();
        move |()| {
            change(&id, |style| drop(style.rules.remove(index)));
            chosen.set(None);
        }
    };
    let add = {
        let id = id.clone();
        move |()| {
            let width = editor().view.peek().width;
            change(&id, |style| {
                let condition = Condition::Width(Operator::LessEqual, width);
                style.rules[index].when.push(condition);
            });
        }
    };
    rsx! {
        div { class: "conditions",
            for (place , condition) in rule.when.into_iter().enumerate() {
                ConditionEditor { key: "{place}", id: id.clone(), index, place, condition }
            }
            div { class: "tools",
                IconButton {
                    name: t("Добавить условие", "Add a condition"),
                    drawing: icon::ADD,
                    onclick: add,
                }
                // Следующее правило сильнее предыдущего.
                IconButton {
                    name: t("Слабее", "Weaker"),
                    drawing: icon::RAISE,
                    disabled: index == 0,
                    onclick: move |()| weaker(index - 1),
                }
                IconButton {
                    name: t("Сильнее", "Stronger"),
                    drawing: icon::RAISE,
                    turn: 180,
                    disabled: index + 1 == count,
                    onclick: move |()| stronger(index + 1),
                }
                IconButton {
                    name: t("Удалить правило", "Delete the rule"),
                    drawing: icon::REMOVE,
                    onclick: remove,
                }
            }
        }
    }
}

/// Что проверяет условие.
#[derive(Clone, Debug, PartialEq)]
enum Subject {
    Height,
    Width,
    Flag(Flag),
    Layout(String),
    Parameter(String),
}

impl Subject {
    fn of(condition: &Condition) -> Self {
        match condition {
            Condition::Height(..) => Self::Height,
            Condition::Width(..) => Self::Width,
            Condition::Flag(flag, _) => Self::Flag(*flag),
            Condition::Layout(name) => Self::Layout(name.clone()),
            Condition::Parameter(id, ..) => Self::Parameter(id.clone()),
        }
    }

    /// Новое условие об этом: такое, которое сейчас выполняется.
    fn condition(self) -> Condition {
        let editor = editor();
        let view = editor.view.peek();
        match self {
            Self::Height => Condition::Height(Operator::LessEqual, view.height),
            Self::Width => Condition::Width(Operator::LessEqual, view.width),
            Self::Flag(flag) => Condition::Flag(flag, view.flags.contains(&flag)),
            Self::Layout(name) => Condition::Layout(name),
            Self::Parameter(id) => {
                let value = view.parameters.get(&id).copied().unwrap_or_default();
                Condition::Parameter(id, Operator::Equal, value)
            }
        }
    }
}

#[component]
fn ConditionEditor(id: String, index: usize, place: usize, condition: Condition) -> Element {
    let editor = editor();
    let document = editor.document.read();
    let project = document.project();
    let panel = editor.panel();
    let flags = Flag::ALL.into_iter();
    let flags = flags.filter(|flag| flag.test(panel).is_some());
    let layouts = project.panels.get(&panel).map(|design| &design.layouts);

    let mut subjects = vec![
        (
            Subject::Height,
            t("Высота панели", "Panel height").to_owned(),
        ),
        (Subject::Width, t("Ширина панели", "Panel width").to_owned()),
    ];
    subjects.extend(flags.map(|flag| (Subject::Flag(flag), names::flag(flag).to_owned())));
    subjects.extend(layouts.into_iter().flatten().map(|name| {
        let title = format!("{} «{name}»", t("Макет", "Layout"));
        (Subject::Layout(name.clone()), title)
    }));
    subjects.extend(project.parameters.iter().map(|parameter| {
        let subject = Subject::Parameter(parameter.id.clone());
        (subject, parameter.title.clone())
    }));
    let current = Subject::of(&condition);
    let chosen = subjects.iter().position(|(known, _)| *known == current);
    let options: Vec<String> = subjects.iter().map(|(_, name)| name.clone()).collect();

    // Число меняется, пока его печатают, остальное — сразу одним шагом.
    let replace = {
        let id = id.clone();
        move |next: Condition, is_typed: bool| {
            editor.continue_design("condition", |design| {
                if let Some(style) = editing::style_mut(design, &id) {
                    style.rules[index].when[place] = next;
                }
            });
            if !is_typed {
                editor.finish();
            }
        }
    };
    let choose = replace.clone();
    rsx! {
        div { class: "condition",
            SelectField {
                name: t("Если", "If"),
                options,
                chosen,
                onchange: move |index: usize| choose(subjects[index].0.clone().condition(), false),
            }
            match condition {
                Condition::Layout(_) => rsx! {},
                Condition::Flag(flag, expected) => rsx! {
                    SelectField {
                        name: t("Состояние", "State"),
                        options: vec![t("да", "yes").to_owned(), t("нет", "no").to_owned()],
                        chosen: Some(usize::from(!expected)),
                        onchange: move |index| replace(Condition::Flag(flag, index == 0), false),
                    }
                },
                Condition::Height(operator, limit) => rsx! {
                    Comparison {
                        operator,
                        limit,
                        onchange: move |(operator, limit, is_typed)| {
                            replace(Condition::Height(operator, limit), is_typed);
                        },
                    }
                },
                Condition::Width(operator, limit) => rsx! {
                    Comparison {
                        operator,
                        limit,
                        onchange: move |(operator, limit, is_typed)| {
                            replace(Condition::Width(operator, limit), is_typed);
                        },
                    }
                },
                Condition::Parameter(parameter, operator, limit) => rsx! {
                    Comparison {
                        operator,
                        limit: limit as f32,
                        onchange: move |(operator, limit, is_typed): (Operator, f32, bool)| {
                            let limit = limit.round() as i32;
                            replace(Condition::Parameter(parameter.clone(), operator, limit), is_typed);
                        },
                    }
                },
            }
            IconButton {
                name: t("Убрать условие", "Remove the condition"),
                drawing: icon::RESET,
                onclick: move |()| change(&id, |style| drop(style.rules[index].when.remove(place))),
            }
        }
    }
}

/// Сравнение с числом. Третье значение — число ещё печатают.
#[component]
fn Comparison(
    operator: Operator,
    limit: f32,
    onchange: EventHandler<(Operator, f32, bool)>,
) -> Element {
    rsx! {
        SelectField {
            name: t("Сравнение", "Comparison"),
            options: OPERATORS.map(|known| known.sign().to_owned()).to_vec(),
            chosen: OPERATORS.iter().position(|known| *known == operator),
            onchange: move |index: usize| onchange.call((OPERATORS[index], limit, false)),
        }
        NumberField {
            name: t("Число", "Number"),
            value: Some(limit),
            onchange: move |limit| onchange.call((operator, limit, true)),
        }
    }
}
