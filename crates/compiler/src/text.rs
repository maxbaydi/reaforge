//! Запись значений и условий на языке WALTER.

use catalog::Panel;
use project::{Condition, Rule, Scale};

/// Мест в списке координат WALTER.
pub(crate) const SLOTS: usize = 8;

/// Список `[a b c]`. Нули в конце опускаются: пропущенное место и есть ноль.
pub(crate) fn list(values: &[String]) -> String {
    let used = values.iter().rposition(|value| value != "0");
    let used = used.map_or(1, |last| last + 1);
    format!("[{}]", values[..used].join(" "))
}

/// Число без лишних знаков.
pub(crate) fn number(value: f32) -> String {
    // `-0` — тоже ноль, но `list` узнаёт его только по записи «0».
    if value == 0.0 {
        "0".to_owned()
    } else {
        value.to_string()
    }
}

/// Строка в кавычках. Двойные кавычки внутри WALTER записать нельзя.
pub(crate) fn quoted(text: &str) -> String {
    let safe = |c: char| match c {
        '"' => '\'',
        c if c.is_control() => ' ',
        c => c,
    };
    format!("\"{}\"", text.chars().map(safe).collect::<String>())
}

/// Проверка WALTER и то, должна ли она выполняться.
pub(crate) struct Guard {
    test: String,
    expected: bool,
}

/// Условия правила в этом макете. `None` — правило к нему не относится.
pub(crate) fn guards(
    rule: &Rule,
    panel: Panel,
    layout: Option<&str>,
    scale: Scale,
) -> Option<Vec<Guard>> {
    let mut guards = Vec::new();
    for condition in &rule.when {
        let (test, expected) = match condition {
            Condition::Layout(name) if Some(name.as_str()) == layout => continue,
            Condition::Layout(_) => return None,
            Condition::Width(operator, limit) => {
                let limit = number(limit * scale.factor());
                (format!("w{}{limit}", operator.sign()), true)
            }
            Condition::Height(operator, limit) => {
                let limit = number(limit * scale.factor());
                (format!("h{}{limit}", operator.sign()), true)
            }
            Condition::Flag(flag, expected) => {
                let test = flag.test(panel)?;
                let value = number(test.value);
                let text = format!("{}{}{value}", test.variable, test.operator.sign());
                (text, *expected)
            }
            Condition::Parameter(name, operator, value) => {
                (format!("{name}{}{value}", operator.sign()), true)
            }
        };
        guards.push(Guard { test, expected });
    }
    Some(guards)
}

/// Выражение, которое действует при всех условиях, а иначе оставляет прежнее
/// значение (`.`).
pub(crate) fn guarded(guards: &[Guard], value: String) -> String {
    guards.iter().rfold(value, |inner, guard| {
        let test = &guard.test;
        if guard.expected {
            format!("{test} {inner} .")
        } else {
            format!("{test} . {inner}")
        }
    })
}
