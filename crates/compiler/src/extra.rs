//! То, что тема добавляет на панель сама: накладки фейдеров с заливкой и
//! цифры шкалы рядом с индикатором.

use std::collections::BTreeMap;

use catalog::Panel;
use project::{Design, Project};

use crate::{cover, marks};

/// Панель вместе с добавленными элементами.
pub(crate) struct Extended {
    pub design: Design,
    /// Накладки и фейдер каждой.
    pub covers: BTreeMap<String, cover::Cover>,
    /// Цифры шкалы и индикатор каждой.
    pub marks: BTreeMap<String, marks::Place>,
}

pub(crate) fn extended(project: &Project, panel: Panel, design: &Design) -> Extended {
    let covered = cover::covered(project, panel, design);
    let (design, marks) = marks::marked(project, panel, &covered.design);
    Extended {
        design,
        covers: covered.covers,
        marks,
    }
}
