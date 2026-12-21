//! Области, которые закрашивают ключи цветов.

use theme_io::{Group, group_keys, is_color};

#[test]
fn blend_modes_and_flags_are_not_colors() {
    for key in [
        "marquee_drawmode",
        "col_mi_fade2_drawmode",
        "col_nodarkmodemiscwnd",
        "peaksedges",
    ] {
        assert!(!is_color(key), "{key}");
        assert_eq!(Group::of(key), Group::Modes);
    }
    assert!(is_color("COL_MAIN_BG"));
}

#[test]
fn specific_rules_win_over_general() {
    for (key, group) in [
        ("col_vubot", Group::Meters),
        ("col_mi_bg", Group::Items),
        ("col_env1", Group::Envelopes),
        ("col_mixerbg", Group::Mcp),
        ("col_cursor", Group::Arrange),
        ("midi_grid1", Group::Midi),
        ("col_something_new", Group::Other),
        ("brand_new_key", Group::Other),
    ] {
        assert_eq!(Group::of(key), group, "{key}");
    }
}

#[test]
fn grouping_keeps_every_key_once() {
    let keys = ["col_vubot", "col_main_bg", "x_drawmode", "col_main_text"];
    let grouped = group_keys(keys);
    let order: Vec<Group> = grouped.iter().map(|(group, _)| *group).collect();
    assert_eq!(order, [Group::Main, Group::Meters, Group::Modes]);
    assert_eq!(grouped[0].1, ["col_main_bg", "col_main_text"]);
    assert_eq!(
        grouped
            .iter()
            .map(|(_, members)| members.len())
            .sum::<usize>(),
        keys.len()
    );
}
