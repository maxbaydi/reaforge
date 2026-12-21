//! Сверка раскладки ReaForge с настоящим REAPER.
//!
//! ```sh
//! cargo run -p oracle                         # сверка
//! cargo run -p oracle -- тема.reaforge.json   # снимки темы
//! ```
//!
//! Тема ставится в отдельный REAPER со своей папкой настроек, окно снимается, и
//! положение элементов на снимке сравнивается с расчётом. Допуск — ноль точек.
//! С файлом темы программа ничего не сверяет, а снимает окно с демонстрационным
//! проектом. Если REAPER уже открыт, проверка не запускается.

mod art;
mod elements;
mod lab;
mod language;
mod panels;
mod picture;
mod plates;
mod report;
mod series;
mod show;

use std::process::ExitCode;

use lab::{Lab, Outcome};
use report::Report;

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

fn run() -> Outcome<usize> {
    if let Some(theme) = std::env::args_os().nth(1) {
        show::run(theme.as_ref())?;
        return Ok(0);
    }
    let lab = Lab::start()?;
    let mut report = Report::default();
    let problem = lab.check_bridge().err().map(|error| error.to_string());
    report.check("ответ на запрос", problem);
    let mut failed = report.section("Мост редактора");
    // Порядок важен: пробам языка нужно окно без микшера и мастера, остальные
    // проверки их открывают.
    language::check(&lab, &mut report)?;
    failed += report.section("Правила языка");
    panels::check(&lab, &mut report)?;
    failed += report.section("Собранная тема");
    elements::check(&lab, &mut report)?;
    failed += report.section("Настоящие элементы");
    art::check(&lab, &mut report)?;
    failed += report.section("Графика");
    plates::check(&lab, &mut report)?;
    failed += report.section("Пластины");
    series::check(&lab, &mut report)?;
    failed += report.section("Вторая тема серии");
    Ok(failed)
}
