//! Цифры на шкале индикатора: когда их видно и как их убирают.

use catalog::{Panel, Property};
use editing::{scale_shown, set_scale, style, style_mut};
use preview::{Board, Piece, State};
use project::{Paint, Project, Role, Scale, Value};

const METER: &str = "meter";

/// Индикатор панели такой ширины, каким его покажет холст.
fn meter(project: &Project, panel: Panel, scale: Scale) -> Piece {
    let board = Board::new(project, panel, None, scale).unwrap();
    let mut state = State::new(0.0, 520.0);
    state.width = board.base_size(&state).0.max(320.0);
    let mut pieces = board.arrange(&state).into_iter();
    pieces.find(|piece| piece.id == METER).unwrap()
}

fn widen(project: &mut Project, panel: Panel, width: f32) {
    let design = project.panels.get_mut(&panel).unwrap();
    let style = style_mut(design, METER).unwrap();
    style.props.insert(Property::Width, Value::Number(width));
}

fn switch(project: &mut Project, panel: Panel, shown: bool) {
    set_scale(project.panels.get_mut(&panel).unwrap(), shown);
}

#[test]
fn a_wide_meter_shows_numbers() {
    // Проверено в REAPER 7.84: цифры появляются с 13 точек экрана.
    let mut project = Project::starter();
    for (width, is_shown) in [(12.0, false), (13.0, true), (24.0, true)] {
        widen(&mut project, Panel::Mixer, width);
        let piece = meter(&project, Panel::Mixer, Scale::Normal);
        assert_eq!(piece.scale.is_some(), is_shown, "ширина {width}");
    }
}

#[test]
fn a_big_screen_makes_a_narrow_meter_wide() {
    let mut project = Project::starter();
    widen(&mut project, Panel::Mixer, 10.0);
    let at = |scale| meter(&project, Panel::Mixer, scale).scale.is_some();
    assert!(!at(Scale::Normal));
    assert!(at(Scale::ALL[1]), "на 150 % это уже 15 точек");
}

#[test]
fn the_master_strip_always_has_numbers() {
    let mut project = Project::starter();
    widen(&mut project, Panel::MasterMixer, 8.0);
    let piece = meter(&project, Panel::MasterMixer, Scale::Normal);
    assert!(piece.scale.is_some());
}

#[test]
fn numbers_can_be_hidden_and_shown_again() {
    for panel in [Panel::Mixer, Panel::MasterMixer] {
        let mut project = Project::starter();
        widen(&mut project, panel, 30.0);
        let before = project.clone();
        assert_eq!(scale_shown(&project.panels[&panel]), Some(true));
        switch(&mut project, panel, false);
        assert_eq!(scale_shown(&project.panels[&panel]), Some(false));
        assert_eq!(meter(&project, panel, Scale::Normal).scale, None);
        assert_eq!(project.problems(), [], "{panel:?}");
        switch(&mut project, panel, true);
        assert_eq!(project, before, "{panel:?}: следов не осталось");
    }
}

#[test]
fn a_rule_cannot_bring_hidden_numbers_back() {
    let mut project = Project::starter();
    let design = project.panels.get_mut(&Panel::Mixer).unwrap();
    let meter_style = style_mut(design, METER).unwrap();
    let rule = editing::add_rule(meter_style, Vec::new());
    let accent = Value::Paint(Paint::Role {
        role: Role::Accent,
        alpha: 255,
    });
    let set = &mut meter_style.rules[rule].set;
    set.insert(Property::ScaleUnlitTop, accent);
    set.insert(Property::Width, Value::Number(30.0));
    switch(&mut project, Panel::Mixer, false);
    let design = &project.panels[&Panel::Mixer];
    let set = &style(design, METER).unwrap().rules[rule].set;
    assert!(!set.contains_key(&Property::ScaleUnlitTop));
    assert!(set.contains_key(&Property::Width), "остальное на месте");
}

#[test]
fn numbers_take_the_colors_of_the_theme() {
    let mut project = Project::starter();
    widen(&mut project, Panel::Mixer, 30.0);
    let design = project.panels.get_mut(&Panel::Mixer).unwrap();
    let props = &mut style_mut(design, METER).unwrap().props;
    for (property, color) in [
        (Property::ScaleUnlitTop, "#102030"),
        (Property::ScaleUnlitBottom, "#405060"),
    ] {
        let color = color.parse().unwrap();
        let paint = Paint::Fixed { color, alpha: 255 };
        props.insert(property, Value::Paint(paint));
    }
    let piece = meter(&project, Panel::Mixer, Scale::Normal);
    let expected = [[0x10, 0x20, 0x30, 255], [0x40, 0x50, 0x60, 255]];
    assert_eq!(piece.scale, Some(expected));
}

#[test]
fn only_meters_have_a_scale() {
    let mut project = Project::starter();
    let before = project.clone();
    assert_eq!(scale_shown(&project.panels[&Panel::Envelope]), None);
    switch(&mut project, Panel::Envelope, false);
    assert_eq!(project, before, "у огибающей индикатора нет");
    let board = Board::new(&project, Panel::Mixer, None, Scale::Normal).unwrap();
    let pieces = board.arrange(&State::new(90.0, 520.0));
    let mut others = pieces.iter().filter(|piece| piece.id != METER);
    assert!(others.all(|piece| piece.scale.is_none()));
}
