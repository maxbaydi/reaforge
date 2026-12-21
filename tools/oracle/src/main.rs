//! Сверка вычислителя WALTER с настоящим REAPER.
//!
//! ```sh
//! cargo run -p oracle                # запускает отдельный REAPER и закрывает его
//! ```
//!
//! Каждая проба — элемент панели трека, залитый своим цветом. Тема ставится в
//! REAPER с отдельной папкой настроек, окно снимается, и прямоугольник каждого
//! цвета сравнивается с тем, что посчитал вычислитель.

mod lab;
mod probes;

use std::process::ExitCode;

use image::RgbImage;
use lab::{Lab, TrackState};
use probes::{PANEL, Probe, color, theme_source};
use walter::{Area, Env, Program, place};

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(failed) => {
            println!("\nНе совпало: {failed}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<usize, Box<dyn std::error::Error>> {
    let mut lab = Lab::start()?;
    let source = theme_source();
    lab.apply(&source)?;
    let program = Program::parse(&source);
    let mut failed = 0;
    for state in TrackState::ALL {
        lab.set_track(&state)?;
        failed += compare(&program, &state, &lab.capture(state.name)?);
    }
    Ok(failed)
}

fn compare(program: &Program, state: &TrackState, window: &RgbImage) -> usize {
    let Some(panel) = find(window, color(PANEL)) else {
        println!("{}: панель трека не найдена на снимке", state.name);
        return 1;
    };
    let size = (panel.right - panel.left, panel.bottom - panel.top);
    let env = Env::reaper(size.0, size.1)
        .with("track_selected", f32::from(state.selected))
        .with("recarm", f32::from(state.armed));
    let output = program.evaluate(None, &env);
    let base = output
        .get("tcp.size")
        .map_or(size, |size| (size[0], size[1]));

    println!("\n{} — панель {}×{}", state.name, size.0, size.1);
    let mut failed = 0;
    for (index, probe) in Probe::ALL.iter().enumerate() {
        let coords = output.get(&probe.element()).unwrap_or_default();
        let expected = visible(place(&coords, base, size), size);
        let found = find(window, color(index)).map(|area| Area {
            left: area.left - panel.left,
            top: area.top - panel.top,
            right: area.right - panel.left,
            bottom: area.bottom - panel.top,
        });
        let same = expected == found;
        failed += usize::from(!same);
        println!(
            "  {} {:<26} ждём {}, видим {}",
            if same { "✓" } else { "✗" },
            probe.name,
            show(expected),
            show(found)
        );
    }
    failed
}

/// Видимая часть элемента: за край панели он не выходит.
fn visible(area: Area, size: (f32, f32)) -> Option<Area> {
    let shown = Area {
        left: area.left.max(0.0),
        top: area.top.max(0.0),
        right: area.right.min(size.0),
        bottom: area.bottom.min(size.1),
    };
    (!shown.is_empty()).then_some(shown)
}

fn show(area: Option<Area>) -> String {
    area.map_or("скрыт".into(), |a| {
        format!("[{} {} {} {}]", a.left, a.top, a.right, a.bottom)
    })
}

/// Прямоугольник, который занимает цвет на снимке.
fn find(window: &RgbImage, color: [u8; 3]) -> Option<Area> {
    let mut area: Option<Area> = None;
    for (x, y, _) in window.enumerate_pixels().filter(|(_, _, p)| p.0 == color) {
        let (x, y) = (x as f32, y as f32);
        let known = area.get_or_insert(Area {
            left: x,
            top: y,
            right: x + 1.0,
            bottom: y + 1.0,
        });
        known.left = known.left.min(x);
        known.top = known.top.min(y);
        known.right = known.right.max(x + 1.0);
        known.bottom = known.bottom.max(y + 1.0);
    }
    area
}
