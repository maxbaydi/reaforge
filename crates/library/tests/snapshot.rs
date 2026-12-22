//! Палитра, снятая с картинки: какие цвета находятся сами и чем заменяются те,
//! которых на картинке нет.

use library::palette_of;
use project::{Palette, Role};
use theme_io::Color;

fn color(text: &str) -> Color {
    text.parse().unwrap()
}

/// Картинка, в которой каждый цвет занимает столько точек.
fn picture(areas: &[(&str, usize)]) -> Vec<[u8; 3]> {
    let paint = |&(text, count): &(&str, usize)| {
        let Color { r, g, b } = color(text);
        std::iter::repeat_n([r, g, b], count)
    };
    areas.iter().flat_map(paint).collect()
}

/// Тёмное окно с двумя цветными дорожками и кнопками.
const DARK: [(&str, usize); 14] = [
    ("#2b2c31", 40_000),
    ("#34363a", 22_000),
    ("#3e4146", 6_000),
    ("#1f2125", 5_000),
    ("#17191d", 3_000),
    ("#55585f", 1_500),
    ("#e22eff", 9_000),
    ("#23523b", 7_000),
    ("#e6e7ea", 900),
    ("#a3a6ad", 600),
    ("#e8694a", 90),
    ("#f0c93f", 110),
    ("#7abccc", 80),
    ("#8ab284", 70),
];

/// Яркость, которой хватает для сравнения.
fn light(color: Color) -> u32 {
    u32::from(color.r) * 3 + u32::from(color.g) * 6 + u32::from(color.b)
}

#[test]
fn backgrounds_come_from_the_picture() {
    let palette = palette_of(&picture(&DARK), &Palette::default()).unwrap();
    let expected = [
        (Role::Ground, "#2b2c31"),
        (Role::Panel, "#34363a"),
        (Role::PanelRaised, "#3e4146"),
        (Role::PanelSunken, "#1f2125"),
        (Role::Field, "#17191d"),
        (Role::Control, "#55585f"),
        (Role::Text, "#e6e7ea"),
        (Role::TextQuiet, "#a3a6ad"),
    ];
    for (role, text) in expected {
        assert_eq!(palette.color(role), color(text), "{role:?}");
    }
}

#[test]
fn signal_colors_are_found_by_hue() {
    let palette = palette_of(&picture(&DARK), &Palette::default()).unwrap();
    let expected = [
        (Role::Mute, "#e8694a"),
        (Role::Solo, "#f0c93f"),
        (Role::Monitor, "#7abccc"),
        (Role::Automation, "#8ab284"),
    ];
    for (role, text) in expected {
        assert_eq!(palette.color(role), color(text), "{role:?}");
    }
}

#[test]
fn a_wide_area_is_not_a_signal() {
    // Тёмно-синяя дорожка занимает треть снимка, синяя кнопка — точку.
    let blue_track = [
        ("#2b2c31", 50_000),
        ("#1e4164", 30_000),
        ("#e6e7ea", 1_000),
        ("#367bda", 300),
    ];
    let palette = palette_of(&picture(&blue_track), &Palette::default()).unwrap();
    assert_eq!(palette.color(Role::Effects), color("#367bda"));
}

#[test]
fn a_missing_signal_color_stays_as_it_was() {
    let mut base = Palette::default();
    base.set(Role::Solo, color("#ffee00"));
    let gray = [("#2b2c31", 5_000), ("#34363a", 4_000), ("#e6e7ea", 300)];
    let palette = palette_of(&picture(&gray), &base).unwrap();
    assert_eq!(palette.color(Role::Solo), color("#ffee00"));
    assert_eq!(palette.color(Role::Mute), base.color(Role::Mute));
}

#[test]
fn missing_backgrounds_are_derived() {
    // На снимке одна ровная плоскость: остальные фоны строятся вокруг неё.
    let flat = [("#30343c", 9_000), ("#ffffff", 200)];
    let palette = palette_of(&picture(&flat), &Palette::default()).unwrap();
    assert_eq!(palette.color(Role::Ground), color("#30343c"));
    let order = [
        Role::Field,
        Role::PanelSunken,
        Role::Ground,
        Role::Panel,
        Role::PanelRaised,
        Role::Selected,
        Role::Control,
        Role::TextQuiet,
        Role::Text,
    ];
    let lights = order.map(|role| light(palette.color(role)));
    assert!(lights.is_sorted(), "{lights:?}");
    let ground = palette.color(Role::Panel);
    assert!(ground.b > ground.r, "оттенок основы сохраняется");
}

#[test]
fn a_light_picture_gives_a_light_theme() {
    let light_window = [
        ("#d8dade", 30_000),
        ("#c4c7cc", 12_000),
        ("#1c1d20", 900),
        ("#e0483b", 200),
    ];
    let palette = palette_of(&picture(&light_window), &Palette::default()).unwrap();
    assert_eq!(palette.color(Role::Ground), color("#d8dade"));
    assert_eq!(palette.color(Role::Text), color("#1c1d20"));
    assert!(light(palette.color(Role::Control)) < light(palette.color(Role::Ground)));
    assert!(light(palette.color(Role::TextQuiet)) > light(palette.color(Role::Text)));
    assert_eq!(palette.color(Role::Record), color("#e0483b"));
}

#[test]
fn noise_does_not_become_a_color() {
    // Снимок сжат: вокруг каждого цвета есть близкие оттенки.
    let mut pixels = picture(&DARK);
    let shaken = |(at, [r, g, b]): (usize, [u8; 3])| {
        let shift = [0, 1, 2, 1][at % 4];
        [r, g, b].map(|channel: u8| channel.saturating_add(shift))
    };
    pixels = pixels.into_iter().enumerate().map(shaken).collect();
    let palette = palette_of(&pixels, &Palette::default()).unwrap();
    for (role, text) in [(Role::Ground, "#2b2c31"), (Role::Solo, "#f0c93f")] {
        let (found, wanted) = (palette.color(role), color(text));
        let near = |a: u8, b: u8| a.abs_diff(b) <= 2;
        let is_near = near(found.r, wanted.r) && near(found.g, wanted.g) && near(found.b, wanted.b);
        assert!(is_near, "{role:?}: {found}");
    }
}

#[test]
fn an_empty_picture_gives_nothing() {
    assert_eq!(palette_of(&[], &Palette::default()), None);
}
