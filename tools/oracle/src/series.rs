//! Вторая тема серии: панели те же, а палитра, вид тулбара и иконки другие.
//!
//! Проверяется то, чего нет на панелях: цвета окон, кнопки тулбара и прокрутка.

use std::path::PathBuf;

use art::Plan;
use catalog::Window;
use image::RgbaImage;
use library::{Library, Part, SIGN_SETS, Signs};
use project::{Credit, File, Paint, Project, Role, Scale, Shape, Skin, color_keys};

use crate::lab::{Lab, Outcome};
use crate::picture::{Picture, Rgb};
use crate::report::Report;

const PALETTE: &str = "Полночь";
const LOOK: &str = "Плоская";
/// Кнопки главного тулбара, которые REAPER показывает без настройки. Включена
/// кнопка или нет, зависит от настроек, поэтому подходит любое состояние.
const TOOLBAR: [&[&str]; 12] = [
    &["toolbar_new"],
    &["toolbar_load"],
    &["toolbar_save"],
    &["toolbar_projprop"],
    &["toolbar_metro_off", "toolbar_metro_on"],
    &["toolbar_xfade_off", "toolbar_xfade_on"],
    &["toolbar_group_off", "toolbar_group_on"],
    &[
        "toolbar_ripple_off",
        "toolbar_ripple_one",
        "toolbar_ripple_all",
    ],
    &["toolbar_envitem_off", "toolbar_envitem_on"],
    &["toolbar_grid_off", "toolbar_grid_on"],
    &["toolbar_snap_off", "toolbar_snap_on"],
    &["toolbar_lock_off", "toolbar_lock_on"],
];
/// Ползунок прокрутки длиннее любой кнопки.
const THUMB_LENGTH: u32 = 200;

/// Набор иконок без сети: у каждого знака прямоугольник своей ширины.
fn signs() -> Signs {
    let files = SIGN_SETS[0].names().enumerate().map(|(index, (icon, _))| {
        let (width, height) = (4 + index % 12, 4 + index / 12 * 2);
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 18 18\">\
             <path d=\"M1 1h{width}v{height}H1z\"/></svg>"
        );
        (icon, File::new(svg.into_bytes()))
    });
    Signs {
        set: "oracle".into(),
        credit: Credit::default(),
        files: files.collect(),
    }
}

/// Вторая тема из первой: те же действия, что в окне редактора.
fn second_theme() -> Outcome<Project> {
    let items = Library::new(PathBuf::new()).items();
    let part = |name: &str, fits: fn(&Part) -> bool| {
        let known = items.iter();
        let mut known = known.filter(|item| item.names.0 == name && fits(&item.part));
        known.next().map(|item| item.part.clone())
    };
    let palette = part(PALETTE, |part| matches!(part, Part::Palette(_)));
    let look = part(LOOK, |part| matches!(part, Part::Skin(Shape::Button(_))));
    let (Some(Part::Palette(palette)), Some(Part::Skin(shape))) = (palette, look) else {
        return Err("в библиотеке нет нужных заготовок".into());
    };
    let mut project = Project::starter();
    project.name = "ReaForge Series".into();
    project.palette = palette;
    project.art.skins.push(Skin {
        id: LOOK.into(),
        shape,
    });
    project.art.windows.insert(Window::Toolbar, LOOK.into());
    signs().put(&mut project.art);
    Ok(project)
}

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    let mut project = second_theme()?;
    let warnings = lab.apply(&bundle::theme(&project)?)?;
    report.warnings("вторая тема", &warnings);
    shown(lab, &project, "series", report)?;

    // Та же тема одним файлом. Имя русское, палитра прежняя: так видно, что
    // REAPER прочитал именно архив.
    project.name = "Серия".into();
    project.palette = Project::starter().palette;
    let warnings = lab.apply_archive(&bundle::theme(&project)?)?;
    report.warnings("архив", &warnings);
    shown(lab, &project, "archive", report)
}

/// Что REAPER показывает вне панелей: цвета, тулбар и прокрутка.
fn shown(lab: &Lab, project: &Project, name: &str, report: &mut Report) -> Outcome<()> {
    colors(lab, project, report)?;
    let (picture, _) = lab.capture(name)?;
    let sprites = Plan::for_windows(project).sprites(Scale::Normal)?;
    for states in TOOLBAR {
        let frames = states.iter().filter_map(|name| sprites.get(*name));
        let is_shown = frames
            .map(|sprite| sprite.cell(0))
            .any(|frame| find(&picture, &frame));
        let problem = (!is_shown).then(|| "кнопки нет на снимке".to_owned());
        report.check(states[0], problem);
    }
    let [r, g, b, _] = project
        .palette
        .rgba(Paint::role(Role::Control))
        .unwrap_or_default();
    let problem = (!has_row(&picture, [r, g, b])).then(|| "ползунок другого цвета".to_owned());
    report.check("прокрутка", problem);
    Ok(())
}

/// Цвета, которые REAPER прочитал из темы.
fn colors(lab: &Lab, project: &Project, report: &mut Report) -> Outcome<()> {
    let keys = color_keys().iter();
    let keys: Vec<_> = keys
        .filter_map(|key| Some((key.key.as_str(), project.window_color(key)?)))
        .collect();
    let names: Vec<String> = keys.iter().map(|(key, _)| format!("'{key}'")).collect();
    let answer = lab.run(&format!(
        "local lines = {{}}\n\
         for _, key in ipairs({{{}}}) do\n\
           local color = reaper.GetThemeColor(key, 1)\n\
           local r, g, b = reaper.ColorFromNative(color & 0xffffff)\n\
           lines[#lines + 1] = color == -1 and '-' or ('#%02x%02x%02x'):format(r, g, b)\n\
         end\n\
         return table.concat(lines, '\\n')",
        names.join(",")
    ))?;
    let mut found = answer.lines();
    for (key, color) in keys {
        let found = found.next().unwrap_or_default();
        let problem = (found != color.to_string()).then(|| format!("ждём {color}, видим {found}"));
        report.check(key, problem);
    }
    Ok(())
}

/// Есть ли на снимке эта картинка: сравниваются непрозрачные точки.
fn find(picture: &Picture, frame: &RgbaImage) -> bool {
    let points: Vec<(u32, u32, Rgb)> = frame
        .enumerate_pixels()
        .filter(|(_, _, pixel)| pixel[3] == u8::MAX)
        .map(|(x, y, pixel)| (x, y, [pixel[0], pixel[1], pixel[2]]))
        .collect();
    let (width, height) = picture.size();
    let mut places = (0..height).flat_map(|top| (0..width).map(move |left| (left, top)));
    !points.is_empty()
        && places.any(|(left, top)| {
            let mut points = points.iter();
            points.all(|(x, y, color)| picture.pixel(left + x, top + y) == Some(*color))
        })
}

/// Есть ли длинный отрезок одного цвета.
fn has_row(picture: &Picture, color: Rgb) -> bool {
    let (width, height) = picture.size();
    (0..height).any(|y| {
        let mut length = 0;
        (0..width).any(|x| {
            length = if picture.pixel(x, y) == Some(color) {
                length + 1
            } else {
                0
            };
            length >= THUMB_LENGTH
        })
    })
}
