//! Настройки вида REAPER в запросе скрипту и в его ответе.

use catalog::Change;

/// Между шагами.
const BETWEEN: char = ';';
/// Между частями шага.
const WITHIN: char = ':';
const VARIABLE: &str = "v";
const TOGGLE: &str = "t";
const PICK: &str = "p";
/// Между действиями группы.
const AMONG: char = ',';

/// Одна правка настроек вида REAPER.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Настройка из `reaper.ini`.
    Variable { name: String, value: String },
    /// Действие-переключатель: каким ему быть.
    Toggle { action: u32, on: bool },
    /// Одно действие из группы, в которой включено всегда одно.
    Pick { action: u32, among: Vec<u32> },
}

impl Step {
    /// Оба шага меняют в REAPER одно и то же.
    pub fn is_about(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Variable { name, .. }, Self::Variable { name: other, .. }) => name == other,
            (Self::Toggle { action, .. }, Self::Toggle { action: other, .. }) => action == other,
            (Self::Pick { among, .. }, Self::Pick { among: other, .. }) => among == other,
            _ => false,
        }
    }
}

impl From<Change> for Step {
    fn from(change: Change) -> Self {
        match change {
            Change::Variable(name, value) => Self::Variable {
                name: name.to_owned(),
                value: value.to_owned(),
            },
            Change::Toggle(action, on) => Self::Toggle { action, on },
            Change::Pick(action, among) => Self::Pick {
                action,
                among: among.to_vec(),
            },
        }
    }
}

/// Шаги для правок из справочника.
pub fn steps(changes: &[Change]) -> Vec<Step> {
    changes.iter().copied().map(Step::from).collect()
}

pub(crate) fn write(steps: &[Step]) -> String {
    let parts = steps.iter().map(|step| match step {
        Step::Variable { name, value } => [VARIABLE, name, value].join(&WITHIN.to_string()),
        Step::Toggle { action, on } => format!("{TOGGLE}{WITHIN}{action}{WITHIN}{}", u8::from(*on)),
        Step::Pick { action, among } => {
            let among: Vec<String> = among.iter().map(u32::to_string).collect();
            format!(
                "{PICK}{WITHIN}{action}{WITHIN}{}",
                among.join(&AMONG.to_string())
            )
        }
    });
    parts.collect::<Vec<_>>().join(&BETWEEN.to_string())
}

/// Шаги из ответа скрипта. `None` — ответ не разобрать.
pub(crate) fn read(text: &str) -> Option<Vec<Step>> {
    let parts = text.split(BETWEEN).filter(|part| !part.is_empty());
    parts.map(step).collect()
}

fn step(part: &str) -> Option<Step> {
    let mut fields = part.splitn(3, WITHIN);
    let (kind, name, value) = (fields.next()?, fields.next()?, fields.next()?);
    match kind {
        VARIABLE => Some(Step::Variable {
            name: name.to_owned(),
            value: value.to_owned(),
        }),
        TOGGLE => Some(Step::Toggle {
            action: name.parse().ok()?,
            on: match value {
                "0" => false,
                "1" => true,
                _ => return None,
            },
        }),
        PICK => Some(Step::Pick {
            action: name.parse().ok()?,
            among: value
                .split(AMONG)
                .map(str::parse)
                .collect::<Result<_, _>>()
                .ok()?,
        }),
        _ => None,
    }
}
