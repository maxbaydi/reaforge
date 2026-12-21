//! Показ темы: снимки окна REAPER с демонстрационным проектом.

use std::path::Path;

use catalog::Panel;
use project::{Project, Scale};

use crate::lab::{Lab, Outcome};

const DEMO: &str = include_str!("demo.lua");
/// Высота дорожек на снимке.
const TRACK_HEIGHT: f32 = 76.0;

/// Снимает тему из файла проекта в трёх масштабах.
pub fn run(theme: &Path) -> Outcome<()> {
    let project = Project::load(theme)?;
    let lab = Lab::start()?;
    let warnings = lab.apply(&bundle::theme(&project)?)?;
    for warning in &warnings {
        println!("{warning}");
    }
    for scale in Scale::ALL {
        for panel in Panel::ALL {
            lab.set_layout(panel, &scale.layout_name(""))?;
        }
        let height = (TRACK_HEIGHT * scale.factor()) as u32;
        lab.run(&format!("local HEIGHT = {height}\n{DEMO}"))?;
        lab.run("reaper.ThemeLayout_RefreshAll()")?;
        lab.capture(&format!("show-{}", scale.percent()))?;
    }
    println!("Снимки: {}", lab.root().display());
    Ok(())
}
