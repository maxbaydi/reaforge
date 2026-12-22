//! Шрифты надписей.
//!
//! У темы их не больше [`MAX_FONTS`], и надпись помнит только номер. Поэтому свой
//! шрифт одной надписи — это новое место в общем списке, если подходящего нет.

use std::collections::BTreeSet;

use catalog::{Panel, Property};
use project::{Design, MAX_FONTS, Project, Style, Value};
use theme_io::Font;

use crate::View;
use crate::style::{Target, read, style, style_mut, write};

/// Меняет шрифт всей темы. Размеры и толщина букв остаются.
pub fn set_face(project: &mut Project, face: &str) {
    for font in &mut project.fonts {
        face.clone_into(&mut font.face);
    }
    tidy_fonts(project);
}

/// Шрифт, которым надпись набрана сейчас. `None` — его выбирает REAPER.
pub fn font<'a>(project: &'a Project, design: &Design, id: &str, view: &View) -> Option<&'a Font> {
    project.fonts.get(place(style(design, id)?, view)?)
}

/// Даёт надписи этот шрифт, не меняя остальных. `false` — у темы больше нет мест.
pub fn set_font(
    project: &mut Project,
    panel: Panel,
    id: &str,
    view: &View,
    target: Target,
    font: Font,
) -> bool {
    let Some(design) = project.panels.get(&panel) else {
        return false;
    };
    let current = style(design, id).and_then(|style| place(style, view));
    let used = used_by_others(project, panel, id);
    let is_own = |place: &usize| !used.contains(place);
    let ready = project.fonts.iter().position(|known| *known == font);
    // Пока подходит своё место, правка за правкой меняет его же.
    let place = ready.or(current.filter(is_own)).or_else(|| {
        let end = project.fonts.len();
        let places = 0..MAX_FONTS.min(end + 1);
        places
            .into_iter()
            .rfind(|place| *place == end || is_own(place))
    });
    let Some(place) = place else {
        tidy_fonts(project);
        return false;
    };
    match project.fonts.get_mut(place) {
        Some(known) => *known = font,
        None => project.fonts.push(font),
    }
    let design = project.panels.entry(panel).or_default();
    if let Some(style) = style_mut(design, id) {
        let number = Value::Number(place as f32 + 1.0);
        write(style, view, target, Property::Font, number);
    }
    tidy_fonts(project);
    true
}

/// Убирает из проекта файлы шрифтов, которыми ничего не набрано.
pub fn tidy_fonts(project: &mut Project) {
    let fonts = &project.fonts;
    let is_used = |face: &String| fonts.iter().any(|font| font.face == *face);
    project.font_files.retain(|face, _| is_used(face));
}

/// Место шрифта в списке темы. В проекте места считают от единицы.
fn index(value: &Value) -> Option<usize> {
    match value {
        Value::Number(number) => (*number as usize).checked_sub(1),
        _ => None,
    }
}

fn place(style: &Style, view: &View) -> Option<usize> {
    index(&read(style, view, Property::Font)?)
}

/// Места, которыми пользуется кто-то, кроме этой надписи.
fn used_by_others(project: &Project, panel: Panel, id: &str) -> BTreeSet<usize> {
    let mut used = BTreeSet::new();
    for (known, design) in &project.panels {
        let elements = design.elements.iter();
        let others = elements.filter(|element| *known != panel || element.id != id);
        for style in others.map(|element| &element.style) {
            let rules = style.rules.iter().map(|rule| &rule.set);
            let fonts = rules
                .chain([&style.props])
                .filter_map(|props| props.get(&Property::Font));
            used.extend(fonts.filter_map(index));
        }
    }
    used
}
