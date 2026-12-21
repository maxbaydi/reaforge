//! Обстановка, в которой видна панель: по ней решается, какие правила действуют.

use std::collections::{BTreeMap, BTreeSet};

use catalog::Flag;
use project::{Condition, Rule};

/// Размер — в пикселях при 100 %.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub layout: Option<String>,
    pub width: f32,
    pub height: f32,
    pub flags: BTreeSet<Flag>,
    /// Значения всех параметров темы, а не только изменённых.
    pub parameters: BTreeMap<String, i32>,
}

impl View {
    pub fn holds(&self, condition: &Condition) -> bool {
        match condition {
            Condition::Layout(name) => self.layout.as_ref() == Some(name),
            Condition::Width(operator, limit) => operator.holds(self.width, *limit),
            Condition::Height(operator, limit) => operator.holds(self.height, *limit),
            Condition::Flag(flag, expected) => self.flags.contains(flag) == *expected,
            Condition::Parameter(name, operator, limit) => {
                let value = self.parameters.get(name);
                value.is_some_and(|value| operator.holds(*value as f32, *limit as f32))
            }
        }
    }

    pub fn applies(&self, rule: &Rule) -> bool {
        rule.when.iter().all(|condition| self.holds(condition))
    }
}
