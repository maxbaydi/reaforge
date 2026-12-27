//! Показ темы: снимки окна REAPER с демонстрационным проектом, редактора MIDI и
//! окна маршрутов.

use std::fs;
use std::path::{Path, PathBuf};

use bridge::steps;
use catalog::Panel;
use project::{Project, Scale};

use crate::lab::{Lab, Outcome};

const DEMO: &str = include_str!("demo.lua");
/// Открывает редактор MIDI для первого клипа первого трека: в нём ноты.
const OPEN_MIDI: &str = "reaper.SelectAllMediaItems(0, false)\n\
    reaper.SetMediaItemSelected(reaper.GetMediaItem(0, 0), true)\n\
    reaper.Main_OnCommand(40153, 0)";
const MIDI_EDITOR_CLASS: &str = "REAPERmidieditorwnd";
/// Размер редактора MIDI на снимке: в окне по умолчанию его не разглядеть.
const MIDI_EDITOR_SIZE: (u32, u32) = (1400, 820);
/// Открывает окно маршрутов трека с посылами.
const OPEN_ROUTING: &str = "reaper.SetOnlyTrackSelected(reaper.GetTrack(0, 0))\n\
    reaper.Main_OnCommand(40293, 0)";
/// Начало заголовка: своего класса у окна маршрутов нет.
const ROUTING_TITLE: &str = "Routing for";
/// Высота дорожек на снимке.
const TRACK_HEIGHT: f32 = 76.0;

/// Ставит масштаб: макеты панелей и высоту дорожек.
fn stage(lab: &Lab, scale: Scale) -> Outcome<()> {
    for panel in Panel::ALL {
        lab.set_layout(panel, &scale.layout_name(""))?;
    }
    let height = (TRACK_HEIGHT * scale.factor()) as u32;
    lab.run(&format!("local HEIGHT = {height}\n{DEMO}"))?;
    lab.run("reaper.ThemeLayout_RefreshAll()")?;
    Ok(())
}

/// Снимает окна, открытые рядом с главным.
fn windows(lab: &Lab, name: &str) -> Outcome<()> {
    let editor = (MIDI_EDITOR_CLASS, Some(MIDI_EDITOR_SIZE));
    lab.capture_window(&format!("{name}-midi"), Some(editor))?;
    lab.capture_window(&format!("{name}-routing"), Some((ROUTING_TITLE, None)))?;
    Ok(())
}

/// Снимает тему из файла проекта в трёх масштабах и остальные окна. Настройки
/// вида REAPER, выбранные в теме, включаются так же, как это делает редактор. Сценарии опытов
/// выполняются после этого по очереди в обычном масштабе: окна с итогом каждого
/// снимаются в файлы `show-<имя сценария>*.png`.
pub fn run(theme: &Path, experiments: &[PathBuf]) -> Outcome<()> {
    let project = Project::load(theme)?;
    let lab = Lab::start()?;
    let warnings = lab.apply(&bundle::theme(&project)?)?;
    for warning in &warnings {
        println!("{warning}");
    }
    let view = steps(&project.view_changes());
    let changed = lab.set_view(&view)?;
    if !view.is_empty() {
        println!(
            "Настройки вида REAPER: изменено {} из {}",
            changed.len(),
            view.len()
        );
    }
    for scale in Scale::ALL {
        stage(&lab, scale)?;
        lab.capture(&format!("show-{}", scale.percent()))?;
    }
    // Повторная команда окно маршрутов закрыла бы, поэтому открывается оно один раз.
    lab.run(OPEN_MIDI)?;
    lab.run(OPEN_ROUTING)?;
    windows(&lab, "show")?;
    if !experiments.is_empty() {
        stage(&lab, Scale::Normal)?;
    }
    for script in experiments {
        let name = script.file_stem().and_then(|name| name.to_str());
        let name = name.ok_or("у сценария опыта нет имени")?;
        println!("{name}: {}", lab.run(&fs::read_to_string(script)?)?);
        lab.capture(&format!("show-{name}"))?;
        windows(&lab, &format!("show-{name}"))?;
    }
    println!("Снимки: {}", lab.root().display());
    Ok(())
}
