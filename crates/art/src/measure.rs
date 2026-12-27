//! Настоящий размер элемента на панели базового размера.
//!
//! В группе элемент растёт вместе с ней, и его собственные ширина и высота —
//! только начало. Остальным картинкам это не важно: REAPER растягивает их
//! середину. Рисунок поверх индикатора он растягивает целиком, и чёткий он только
//! в своём размере.

use catalog::{Panel, Property};
use compiler::Compiler;
use project::{Project, Scale, Value};
use walter::{Env, Output, Program};

/// Раскладка панели при её базовом размере. `None` — проект не собирается.
pub(crate) struct Measure {
    panel: Panel,
    output: Output,
}

impl Measure {
    pub fn new(project: &Project, panel: Panel) -> Option<Self> {
        let compiler = Compiler::new(project).ok()?;
        let props = &project.panels.get(&panel)?.style.props;
        let side = |side| match props.get(&side) {
            Some(Value::Number(length)) => Some(*length),
            _ => None,
        };
        let mut env = Env::reaper(side(Property::Width)?, side(Property::Height)?);
        for parameter in &project.parameters {
            env.set(&parameter.id, parameter.default as f32);
        }
        let source = compiler.panel(panel, None, Scale::Normal);
        let output = Program::parse(&source).evaluate(None, &env);
        Some(Self { panel, output })
    }

    /// Ширина и высота. `None` — элемента сейчас не видно.
    pub fn size(&self, id: &str) -> Option<(f32, f32)> {
        let place = self.output.get(&catalog::name(self.panel, id, ""))?;
        let [_, _, width, height, ..] = place;
        (width > 0.0 && height > 0.0).then_some((width, height))
    }
}
