//! Сборка маленькой темы и расчёт её раскладки.

use catalog::Panel;
use compiler::Compiler;
use project::{Project, Scale};
use serde_json::{Value, json};
use walter::{Area, Env, Output, Program, place};

/// Проект, в котором описана одна панель треков.
pub fn track_project(design: Value) -> Project {
    let document = json!({
        "format": 1,
        "name": "Проба",
        "fonts": [
            {"face": "Inter", "size": 11},
            {"face": "Inter", "size": 14, "weight": 700},
        ],
        "parameters": [{"id": "compact", "title": "Компактно", "default": 0, "min": 0, "max": 2}],
        "panels": {"track": design},
    });
    Project::from_json(&document.to_string()).expect("проба читается")
}

pub struct View {
    output: Output,
    size: (f32, f32),
    prefix: &'static str,
}

impl View {
    pub fn new(project: &Project, size: (f32, f32)) -> Self {
        Self::with(project, None, Scale::Normal, size, &[])
    }

    pub fn with(
        project: &Project,
        layout: Option<&str>,
        scale: Scale,
        size: (f32, f32),
        state: &[(&str, f32)],
    ) -> Self {
        Self::on(project, Panel::Track, layout, scale, size, state)
    }

    /// То же для любой панели проекта.
    pub fn on(
        project: &Project,
        panel: Panel,
        layout: Option<&str>,
        scale: Scale,
        size: (f32, f32),
        state: &[(&str, f32)],
    ) -> Self {
        let source = Compiler::new(project)
            .expect("проект без ошибок")
            .panel(panel, layout, scale);
        let program = Program::parse(&source);
        assert_eq!(program.diagnostics(), [], "{source}");
        let mut env = Env::reaper(size.0, size.1);
        for (name, value) in state {
            env.set(name, *value);
        }
        Self {
            output: program.evaluate(None, &env),
            size,
            prefix: panel.prefix(),
        }
    }

    /// Место элемента: `[слева, сверху, справа, снизу]`. `None` — скрыт.
    pub fn area(&self, id: &str) -> Option<[f32; 4]> {
        let prefix = self.prefix;
        let size = self.output.get(&format!("{prefix}.size"));
        let [width, height, ..] = size.expect("размер панели");
        let coords = self.output.get(&format!("{prefix}.{id}"))?;
        let area = place(&coords, (width, height), self.size);
        let Area {
            left,
            top,
            right,
            bottom,
        } = area;
        (!area.is_empty()).then_some([left, top, right, bottom])
    }

    pub fn value(&self, name: &str) -> Option<[f32; 8]> {
        self.output.get(name)
    }
}
