//! Смена шрифта: во всей теме и у одной надписи.

use catalog::{Flag, Panel, Property};
use editing::{Target, View, font, read, set_face, set_font, style, style_mut};
use project::{Condition, FontFile, MAX_FONTS, Project, Value};
use theme_io::Font;

const LABEL: &str = "label";
const VOLUME: &str = "volume.label";

/// Тема, где название трека и значение громкости набраны первым шрифтом.
fn project() -> Project {
    let mut project = Project::starter();
    project.fonts.truncate(2);
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    for id in [LABEL, VOLUME] {
        let style = style_mut(design, id).unwrap();
        style.props.insert(Property::Font, Value::Number(1.0));
        for rule in &mut style.rules {
            rule.set.remove(&Property::Font);
        }
    }
    project
}

fn shown<'a>(project: &'a Project, id: &str, view: &View) -> &'a Font {
    font(project, &project.panels[&Panel::Track], id, view).unwrap()
}

fn restyle(project: &mut Project, id: &str, change: impl FnOnce(&mut Font)) -> bool {
    let view = View::default();
    let mut wanted = shown(project, id, &view).clone();
    change(&mut wanted);
    set_font(project, Panel::Track, id, &view, Target::Visible, wanted)
}

#[test]
fn the_whole_theme_changes_its_face_at_once() {
    let mut project = project();
    let before = project.fonts.clone();
    set_face(&mut project, "Georgia");
    for (font, old) in project.fonts.iter().zip(&before) {
        assert_eq!(font.face, "Georgia");
        let kept = (font.size, font.weight, font.italic);
        assert_eq!(kept, (old.size, old.weight, old.italic));
    }
    assert_eq!(project.problems(), []);
}

#[test]
fn one_text_gets_its_own_font() {
    let mut project = project();
    let old = project.fonts[0].clone();
    assert!(restyle(&mut project, LABEL, |font| font.face = "Georgia".into()));
    let view = View::default();
    assert_eq!(shown(&project, LABEL, &view).face, "Georgia");
    assert_eq!(shown(&project, LABEL, &view).size, old.size);
    assert_eq!(*shown(&project, VOLUME, &view), old, "остальные прежние");
    assert_eq!(project.fonts.len(), 3);
    assert_eq!(project.problems(), []);
}

#[test]
fn further_changes_reuse_the_same_place() {
    let mut project = project();
    // Так приходит набор размера: каждая цифра — отдельная правка.
    for size in [1, 14, 15, 16] {
        assert!(restyle(&mut project, LABEL, |font| font.size = size));
    }
    assert_eq!(shown(&project, LABEL, &View::default()).size, 16);
    assert_eq!(project.fonts.len(), 3, "лишних шрифтов не появилось");
}

#[test]
fn a_ready_font_is_used_again() {
    let mut project = project();
    let second = project.fonts[1].clone();
    assert!(restyle(&mut project, LABEL, |font| *font = second.clone()));
    assert_eq!(project.fonts.len(), 2);
    let design = &project.panels[&Panel::Track];
    let number = read(
        style(design, LABEL).unwrap(),
        &View::default(),
        Property::Font,
    );
    assert_eq!(number, Some(Value::Number(2.0)));
}

/// Занимает все места: каждый шрифт нужен хотя бы одной надписи.
fn fill(project: &mut Project) {
    let used = [LABEL, VOLUME, "value", "trackidx", "recinput"];
    project.fonts.resize(MAX_FONTS, project.fonts[0].clone());
    for (index, font) in project.fonts.iter_mut().enumerate() {
        font.size = 20 + index as u16;
    }
    for design in project.panels.values_mut() {
        let ids: Vec<String> = design
            .elements
            .iter()
            .map(|known| known.id.clone())
            .collect();
        for id in ids {
            let place = used.iter().position(|known| *known == id).unwrap_or(0);
            let style = style_mut(design, &id).unwrap();
            for props in style.rules.iter_mut().map(|rule| &mut rule.set) {
                props.remove(&Property::Font);
            }
            let number = Value::Number(place as f32 + 1.0);
            let own = style.props.contains_key(&Property::Font);
            if own {
                style.props.insert(Property::Font, number);
            }
        }
    }
    let elements = project.panels.values().flat_map(|design| &design.elements);
    let known = elements.filter(|element| used.contains(&element.id.as_str()));
    let numbers = known.filter_map(|element| element.style.props.get(&Property::Font));
    for place in 1..=MAX_FONTS {
        let number = Value::Number(place as f32);
        assert!(
            numbers.clone().any(|known| *known == number),
            "место {place} свободно"
        );
    }
}

#[test]
fn a_sixth_font_is_refused() {
    let mut project = project();
    fill(&mut project);
    // Первым шрифтом набраны и другие надписи, а свободных мест больше нет.
    let before = project.clone();
    assert!(!restyle(&mut project, LABEL, |font| font.face = "Georgia".into()));
    assert_eq!(project, before);
}

#[test]
fn an_unused_place_is_taken_when_there_is_no_other() {
    let mut project = project();
    fill(&mut project);
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let input = style_mut(design, "recinput").unwrap();
    input.props.insert(Property::Font, Value::Number(1.0));
    assert!(restyle(&mut project, LABEL, |font| font.face = "Georgia".into()));
    assert_eq!(project.fonts.len(), MAX_FONTS);
    assert_eq!(project.fonts[4].face, "Georgia");
}

#[test]
fn a_rule_gets_its_own_font() {
    let mut project = project();
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let selected = vec![Condition::Flag(Flag::Selected, true)];
    let rule = editing::add_rule(style_mut(design, LABEL).unwrap(), selected);
    let plain = View::default();
    let view = View {
        flags: [Flag::Selected].into(),
        ..View::default()
    };
    let bold = Font {
        weight: 700,
        ..shown(&project, LABEL, &plain).clone()
    };
    let target = Target::Rule(rule);
    assert!(set_font(
        &mut project,
        Panel::Track,
        LABEL,
        &view,
        target,
        bold.clone()
    ));
    assert_eq!(*shown(&project, LABEL, &view), bold);
    assert_ne!(*shown(&project, LABEL, &plain), bold);
}

#[test]
fn a_text_without_a_font_has_none() {
    let mut project = project();
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let label = style_mut(design, LABEL).unwrap();
    label.props.remove(&Property::Font);
    let design = &project.panels[&Panel::Track];
    assert_eq!(font(&project, design, LABEL, &View::default()), None);
    assert_eq!(font(&project, design, "нет такого", &View::default()), None);
}

fn file(text: &str) -> FontFile {
    FontFile::new(text.as_bytes().to_vec())
}

#[test]
fn font_files_nobody_uses_are_dropped() {
    let mut project = project();
    project.font_files.insert("Georgia".into(), file("новый"));
    set_face(&mut project, "Georgia");
    assert_eq!(project.font_files.keys().collect::<Vec<_>>(), ["Georgia"]);
    // Свой шрифт одной надписи тоже нужен.
    project
        .font_files
        .insert("Courier".into(), file("ещё один"));
    assert!(restyle(&mut project, LABEL, |font| font.face = "Courier".into()));
    assert_eq!(project.font_files.len(), 2);
    set_face(&mut project, "Arial");
    assert!(project.font_files.is_empty());
}

#[test]
fn a_refused_font_leaves_no_file() {
    let mut project = project();
    fill(&mut project);
    project.font_files.insert("Georgia".into(), file("лишний"));
    assert!(!restyle(&mut project, LABEL, |font| font.face = "Georgia".into()));
    assert!(project.font_files.is_empty());
}
