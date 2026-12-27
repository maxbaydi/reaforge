//! Окраска панели в цвет трека: сколько цвета у обычного трека и у выделенного.

use catalog::{Flag, Operator, Panel, Property};
use editing::{Tint, View, read, set_tint, style, tint};
use preview::{Board, State};
use project::{Condition, Paint, Project, Scale, Value};
use theme_io::Color;

const PLATE: &str = "custom.tint";
/// Затемнение под цветом трека.
const SHADE: &str = "custom.shade";

fn view(flags: &[Flag]) -> View {
    View {
        width: 320.0,
        height: 72.0,
        flags: flags.iter().copied().collect(),
        parameters: [("track_colors".to_owned(), 1)].into(),
        ..View::default()
    }
}

/// Цвет подложки при таких состояниях трека. `None` — её не видно.
fn shown(project: &Project, panel: Panel, flags: &[Flag]) -> Option<Paint> {
    let style = style(&project.panels[&panel], PLATE)?;
    let view = view(flags);
    let is_visible = read(style, &view, Property::Visible) != Some(Value::Flag(false));
    match read(style, &view, Property::Background) {
        Some(Value::Paint(paint)) if is_visible => Some(paint),
        _ => None,
    }
}

const COLORED: &[Flag] = &[Flag::Colored];
const CHOSEN: &[Flag] = &[Flag::Colored, Flag::Selected];

#[test]
fn a_ready_tint_is_read() {
    let project = Project::starter();
    let expected = Tint {
        plain: 0x30,
        selected: 0x30,
        ..Tint::default()
    };
    assert_eq!(tint(&project.panels[&Panel::Track]), expected);
    assert_eq!(tint(&project.panels[&Panel::Mixer]), Tint::default());
}

#[test]
fn plain_and_selected_tracks_differ() {
    let mut project = Project::starter();
    let wanted = Tint {
        plain: 0x40,
        selected: 0xa0,
        ..Tint::default()
    };
    set_tint(&mut project, Panel::Track, wanted);
    let panel = |flags| shown(&project, Panel::Track, flags);
    assert_eq!(panel(COLORED), Some(Paint::Track { alpha: 0x40 }));
    assert_eq!(panel(CHOSEN), Some(Paint::Track { alpha: 0xa0 }));
    // У трека без своего цвета красить нечем.
    assert_eq!(panel(&[]), None);
    assert_eq!(panel(&[Flag::Selected]), None);
    assert_eq!(tint(&project.panels[&Panel::Track]), wanted);
    assert_eq!(project.problems(), []);
}

#[test]
fn a_mixer_strip_gets_a_plate_under_everything() {
    let mut project = Project::starter();
    let wanted = Tint {
        plain: 0x70,
        selected: 0x90,
        ..Tint::default()
    };
    set_tint(&mut project, Panel::Mixer, wanted);
    let design = &project.panels[&Panel::Mixer];
    assert_eq!(design.elements.last().unwrap().id, PLATE);
    assert_eq!(tint(design), wanted);
    assert_eq!(project.problems(), []);
    // Подложка занимает всю полосу, какой бы высоты та ни была, и в узком макете.
    for layout in [None, Some("Узкий")] {
        let board = Board::new(&project, Panel::Mixer, layout, Scale::Normal).unwrap();
        let mut state = State::new(0.0, 520.0);
        state.flags.insert(Flag::Colored);
        state.width = board.base_size(&state).0;
        let pieces = board.arrange(&state);
        let plate = pieces.iter().find(|piece| piece.id == PLATE).unwrap();
        let area = plate.area;
        let sides = (area.left, area.top, area.right, area.bottom);
        assert_eq!(sides, (0.0, 0.0, state.width, 520.0), "{layout:?}");
        assert_eq!(plate.fill.map(|[.., alpha]| alpha), Some(0x70));
    }
}

#[test]
fn one_switch_of_the_theme_rules_all_plates() {
    let mut project = Project::starter();
    let wanted = Tint {
        plain: 0x70,
        selected: 0x70,
        ..Tint::default()
    };
    set_tint(&mut project, Panel::Mixer, wanted);
    let switch = Condition::Parameter("track_colors".into(), Operator::Equal, 1);
    let style = style(&project.panels[&Panel::Mixer], PLATE).unwrap();
    assert!(style.rules.iter().all(|rule| rule.when.contains(&switch)));
    // Окраску просят — значит, выключенный по умолчанию параметр включается.
    project.parameters[0].default = 0;
    set_tint(&mut project, Panel::Track, wanted);
    assert_eq!(project.parameters[0].default, 1);
    // А убирая окраску, параметр не трогают: в REAPER его выбирает владелец темы.
    project.parameters[0].default = 0;
    set_tint(&mut project, Panel::Track, Tint::default());
    assert_eq!(project.parameters[0].default, 0);
}

#[test]
fn a_theme_without_the_switch_is_tinted_too() {
    let mut project = Project::starter();
    let tracks = project.panels.get_mut(&Panel::Track).unwrap();
    tracks.elements.retain(|element| element.id != PLATE);
    project.parameters.clear();
    let wanted = Tint {
        plain: 0x20,
        selected: 0x60,
        ..Tint::default()
    };
    set_tint(&mut project, Panel::Track, wanted);
    assert_eq!(tint(&project.panels[&Panel::Track]), wanted);
    assert_eq!(project.problems(), []);
}

#[test]
fn repeated_edits_change_the_same_plate() {
    let mut project = Project::starter();
    let count = |project: &Project, panel| {
        let design = &project.panels[&panel];
        let rules = style(design, PLATE).map_or(0, |style| style.rules.len());
        (design.elements.len(), rules)
    };
    for panel in [Panel::Track, Panel::Mixer] {
        let mut seen = Vec::new();
        for alpha in [10, 200, 0, 120] {
            let wanted = Tint {
                plain: alpha,
                selected: alpha / 2,
                ..Tint::default()
            };
            set_tint(&mut project, panel, wanted);
            assert_eq!(tint(&project.panels[&panel]), wanted);
            seen.push(count(&project, panel));
        }
        assert!(
            seen.iter().all(|now| *now == seen[0]),
            "{panel:?}: {seen:?}"
        );
    }
}

#[test]
fn rules_of_other_states_stay() {
    let mut project = Project::starter();
    let tracks = project.panels.get_mut(&Panel::Track).unwrap();
    let armed = vec![Condition::Flag(Flag::Armed, true)];
    let plate = editing::style_mut(tracks, PLATE).unwrap();
    let rule = editing::add_rule(plate, armed.clone());
    let red = Value::Paint(Paint::role(project::Role::Record));
    plate.rules[rule].set.insert(Property::Background, red);
    let wanted = Tint {
        plain: 0x50,
        selected: 0x80,
        ..Tint::default()
    };
    set_tint(&mut project, Panel::Track, wanted);
    let plate = style(&project.panels[&Panel::Track], PLATE).unwrap();
    let kept = plate.rules.iter().find(|rule| rule.when == armed).unwrap();
    assert_eq!(kept.set[&Property::Background], red);
    assert_eq!(tint(&project.panels[&Panel::Track]), wanted);
}

/// Затемнение под подложкой при таких состояниях трека. `None` — его не видно.
fn shaded(project: &Project, panel: Panel, flags: &[Flag]) -> Option<Paint> {
    let style = style(&project.panels[&panel], SHADE)?;
    let view = view(flags);
    let is_visible = read(style, &view, Property::Visible) != Some(Value::Flag(false));
    match read(style, &view, Property::Background) {
        Some(Value::Paint(paint)) if is_visible => Some(paint),
        _ => None,
    }
}

fn black(alpha: u8) -> Paint {
    Paint::Fixed {
        color: Color::new(0, 0, 0),
        alpha,
    }
}

#[test]
fn a_theme_without_shade_has_none() {
    let project = Project::starter();
    for panel in [Panel::Track, Panel::Mixer] {
        assert_eq!(tint(&project.panels[&panel]).shade, 0);
        assert!(style(&project.panels[&panel], SHADE).is_none());
    }
}

#[test]
fn shade_darkens_the_panel_under_the_track_color() {
    let mut project = Project::starter();
    let wanted = Tint {
        plain: 0x50,
        selected: 0xa0,
        shade: 0x99,
    };
    for panel in [Panel::Track, Panel::Mixer] {
        set_tint(&mut project, panel, wanted);
        let design = &project.panels[&panel];
        assert_eq!(tint(design), wanted);
        // Затемнение лежит под цветом, а цвет — под всеми элементами.
        let ids: Vec<&str> = design
            .elements
            .iter()
            .map(|known| known.id.as_str())
            .collect();
        assert_eq!(ids[ids.len() - 2..], [PLATE, SHADE], "{panel:?}");
        // Оно одно и то же у обычного и у выделенного трека, а без цвета его нет.
        assert_eq!(shaded(&project, panel, COLORED), Some(black(0x99)));
        assert_eq!(shaded(&project, panel, CHOSEN), Some(black(0x99)));
        assert_eq!(shaded(&project, panel, &[]), None);
        assert_eq!(shaded(&project, panel, &[Flag::Selected]), None);
    }
    assert_eq!(project.problems(), []);
}

#[test]
fn shade_obeys_the_switch_of_the_theme() {
    let mut project = Project::starter();
    let wanted = Tint {
        plain: 0x50,
        selected: 0x50,
        shade: 0x80,
    };
    set_tint(&mut project, Panel::Track, wanted);
    let switch = Condition::Parameter("track_colors".into(), Operator::Equal, 1);
    let style = style(&project.panels[&Panel::Track], SHADE).unwrap();
    assert!(style.rules.iter().all(|rule| rule.when.contains(&switch)));
}

#[test]
fn shade_fills_the_whole_strip() {
    let mut project = Project::starter();
    let wanted = Tint {
        plain: 0x50,
        selected: 0x50,
        shade: 0x80,
    };
    set_tint(&mut project, Panel::Mixer, wanted);
    let board = Board::new(&project, Panel::Mixer, None, Scale::Normal).unwrap();
    let mut state = State::new(0.0, 520.0);
    state.flags.insert(Flag::Colored);
    state.width = board.base_size(&state).0;
    let pieces = board.arrange(&state);
    let shade = pieces.iter().find(|piece| piece.id == SHADE).unwrap();
    let area = shade.area;
    let sides = (area.left, area.top, area.right, area.bottom);
    assert_eq!(sides, (0.0, 0.0, state.width, 520.0));
    assert_eq!(shade.fill, Some([0, 0, 0, 0x80]));
}

#[test]
fn shade_is_changed_in_place_and_can_be_taken_away() {
    let mut project = Project::starter();
    let count = |project: &Project| project.panels[&Panel::Track].elements.len();
    let mut wanted = Tint {
        plain: 0x50,
        selected: 0x70,
        shade: 0x80,
    };
    set_tint(&mut project, Panel::Track, wanted);
    let elements = count(&project);
    for shade in [0x10, 0xff, 0x40] {
        wanted.shade = shade;
        set_tint(&mut project, Panel::Track, wanted);
        assert_eq!(count(&project), elements);
        assert_eq!(tint(&project.panels[&Panel::Track]), wanted);
    }
    wanted.shade = 0;
    set_tint(&mut project, Panel::Track, wanted);
    assert_eq!(tint(&project.panels[&Panel::Track]), wanted);
    assert_eq!(shaded(&project, Panel::Track, COLORED), None);
    // Цвет трека от этого не меняется.
    let panel = shown(&project, Panel::Track, CHOSEN);
    assert_eq!(panel, Some(Paint::Track { alpha: 0x70 }));
    assert_eq!(project.problems(), []);
}
