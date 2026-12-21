//! Настоящие элементы REAPER: кнопка с одноцветной картинкой и текст с заливкой
//! должны занять ровно то место, которое им назначила тема.

use std::collections::BTreeMap;
use std::io::Cursor;

use bridge::ThemeFiles;
use catalog::{Format, Kind, Panel, Property};
use compiler::Compiler;
use image::{ImageFormat, Rgb as Pixel, RgbImage};
use preview::{Board, State};
use project::{Paint, Project, Scale, Value};
use theme_io::Color;
use walter::Area;

use crate::lab::{Lab, Outcome, visible};
use crate::panels::{COVER, cover, options, places, prepare, tracks};
use crate::picture::Rgb;
use crate::report::Report;

/// Размер картинки: три кадра кнопки в ряд.
const IMAGE_SIZE: (u32, u32) = (60, 20);

/// Цвет элемента. Совпадений с цветами темы нет.
fn color(panel: usize, index: usize) -> Rgb {
    [
        203 - panel as u8 * 25,
        5 + index as u8 * 7,
        61 + index as u8 * 5,
    ]
}

fn image(color: Rgb) -> Outcome<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(IMAGE_SIZE.0, IMAGE_SIZE.1, Pixel(color))
        .write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

/// Элемент и цвета, которыми он может быть закрашен.
struct Painted {
    panel: Panel,
    id: String,
    colors: Vec<Rgb>,
}

/// Шаблон с одноцветными элементами, их список и картинки.
fn painted_project() -> (Project, Vec<Painted>, BTreeMap<&'static str, Rgb>) {
    let mut project = Project::starter();
    project.name = "ReaForge Elements".into();
    let mut images = BTreeMap::new();
    let mut painted = Vec::new();
    for (number, (&panel, design)) in project.panels.iter_mut().enumerate() {
        design.elements.retain(|element| element.custom.is_none());
        design.elements.push(cover(design));
        for (index, element) in design.elements.iter_mut().enumerate() {
            let own = color(number, index);
            let fill = Value::Paint(Paint::solid(Color::new(own[0], own[1], own[2])));
            let buttons = catalog::element(panel, &element.id)
                .into_iter()
                .flat_map(|known| known.images.iter().map(move |image| (known.kind, image)))
                .filter(|(kind, image)| image.format(*kind) == Some(Format::Button));
            // Одна картинка может служить нескольким панелям.
            let buttons: Vec<Rgb> = buttons
                .map(|(_, image)| *images.entry(image.name).or_insert(own))
                .collect();
            let colors = match catalog::kind(panel, &element.id) {
                _ if !buttons.is_empty() => buttons,
                Some(Kind::Text | Kind::PlainText | Kind::StatusText) => {
                    element.style.props.insert(Property::Background, fill);
                    for rule in &mut element.style.rules {
                        rule.set.remove(&Property::Background);
                    }
                    vec![own]
                }
                _ => continue,
            };
            painted.push(Painted {
                panel,
                id: element.id.clone(),
                colors,
            });
        }
    }
    (project, painted, images)
}

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    let (project, painted, images) = painted_project();
    let theme = Compiler::new(&project)
        .map_err(|problems| format!("{problems:?}"))?
        .theme();
    let mut files = ThemeFiles::new(&project.name, theme.colors);
    files.add("rtconfig.txt", theme.layout);
    for (name, color) in &images {
        files.add(format!("{name}.png"), image(*color)?);
    }
    prepare(lab)?;
    for panel in Panel::ALL {
        lab.set_layout(panel, "")?;
    }
    report.warnings("шаблон с картинками", &lab.apply(&files)?);
    lab.set_tracks(&tracks(Scale::Normal))?;
    let (picture, _) = lab.capture("elements")?;
    let positions = lab.positions()?;

    for panel in Panel::ALL {
        let ours: Vec<&Painted> = painted
            .iter()
            .filter(|known| known.panel == panel)
            .collect();
        // Кнопки ищутся внутри панели: одни картинки служат нескольким панелям.
        let background = ours.iter().find(|known| known.id == COVER);
        let is_ours = |pixel: Rgb| background.is_some_and(|known| known.colors.contains(&pixel));
        let Some(all) = picture.find(is_ours) else {
            report.check(panel.prefix(), Some("панель не найдена на снимке".into()));
            continue;
        };
        let board = Board::new(&project, panel, None, Scale::Normal)
            .map_err(|problems| format!("{problems:?}"))?;
        for (index, (area, flags)) in places(panel, all, &positions).into_iter().enumerate() {
            let size = (area.right - area.left, area.bottom - area.top);
            let ours: Vec<_> = ours.iter().filter(|known| known.id != COVER).collect();
            let found = ours.iter().map(|known| {
                picture.find_inside(Some(area), |pixel| known.colors.contains(&pixel))
            });
            let found: Vec<Option<Area>> = found.collect();
            let expected = options(panel, flags).into_iter().map(|flags| {
                let mut state = State::new(size.0, size.1);
                state.flags = flags.into_iter().collect();
                let pieces = board.arrange(&state);
                let place = |known: &&&Painted| {
                    let piece = pieces.iter().find(|piece| piece.id == known.id)?;
                    visible(piece.area, size)
                };
                ours.iter().map(place).collect::<Vec<_>>()
            });
            let mistakes = |expected: &Vec<Option<Area>>| {
                expected.iter().zip(&found).filter(|(a, b)| a != b).count()
            };
            let best = expected.min_by_key(mistakes).unwrap_or_default();
            for ((known, expected), found) in ours.iter().zip(best).zip(&found) {
                let place = format!("{}.{} №{}", panel.prefix(), known.id, index + 1);
                report.areas(&place, expected, *found);
            }
        }
    }
    Ok(())
}
