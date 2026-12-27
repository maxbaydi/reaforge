//! Цвета окон REAPER: каждый ключ получает цвет из палитры, тема может его
//! заменить.

use std::collections::BTreeSet;

use project::{Area, ColorKey, Fault, Paint, Project, Role, color_keys};
use theme_io::Color;

fn key(name: &str) -> &'static ColorKey {
    let mut keys = color_keys().iter();
    keys.find(|key| key.key == name).expect(name)
}

fn color(project: &Project, name: &str) -> Color {
    project.window_color(key(name)).expect(name)
}

fn luminance(color: Color) -> f32 {
    let [r, g, b] = [color.r, color.g, color.b].map(|channel| {
        let channel = f32::from(channel) / 255.0;
        match channel <= 0.04045 {
            true => channel / 12.92,
            false => ((channel + 0.055) / 1.055).powf(2.4),
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Светлая палитра: основа светлее текста.
fn light() -> Project {
    let mut project = Project::starter();
    for (role, color) in [
        (Role::Ground, "#d9dbde"),
        (Role::Panel, "#eceef0"),
        (Role::PanelRaised, "#f7f8f9"),
        (Role::PanelSunken, "#e2e4e7"),
        (Role::Selected, "#c3d6ee"),
        (Role::Line, "#b4b8be"),
        (Role::Field, "#ffffff"),
        (Role::Control, "#c9cdd3"),
        (Role::Text, "#1e2126"),
        (Role::TextQuiet, "#4d535c"),
        (Role::TextBright, "#000000"),
    ] {
        project.palette.set(role, color.parse().unwrap());
    }
    project
}

#[test]
fn every_key_is_known_once_and_has_a_name() {
    let names: BTreeSet<&str> = color_keys().iter().map(|key| key.key.as_str()).collect();
    assert_eq!(names.len(), color_keys().len(), "ключи не повторяются");
    assert_eq!(names.len(), 396, "все ключи REAPER 7.84");
    assert!(names.contains("group_0") && names.contains("group_63"));
    for area in Area::ALL {
        assert!(color_keys().iter().any(|key| key.area == area), "{area:?}");
    }
    let project = Project::starter();
    for key in color_keys() {
        let is_color = project.window_color(key).is_some();
        assert_eq!(key.names.is_some(), is_color, "{}", key.key);
        if let Some((russian, english)) = &key.names {
            assert!(!russian.is_empty() && english.is_ascii(), "{}", key.key);
        }
    }
    let (russian, english) = key("group_9").names.clone().unwrap();
    assert_eq!(
        (russian.as_str(), english.as_str()),
        ("Группа 10", "Group 10")
    );
}

#[test]
fn colors_follow_the_palette() {
    let mut project = Project::starter();
    let accent: Color = "#c060ff".parse().unwrap();
    project.palette.set(Role::Accent, accent);
    project.palette.set(Role::Ground, Color::new(0, 0, 0));
    assert_eq!(color(&project, "col_toolbar_text_on"), accent);
    // 42 % пути от акцента к чёрной основе.
    assert_eq!(color(&project, "col_mi_bg"), Color::new(111, 56, 148));
    assert_eq!(color(&project, "score_bg"), "#f4f3ef".parse().unwrap());
    assert_ne!(color(&project, "group_0"), color(&project, "group_1"));
}

#[test]
fn the_theme_may_replace_any_color() {
    let mut project = Project::starter();
    let own = Paint::role(Role::Record);
    project.colors.insert("marker".into(), own);
    project.colors.insert("region".into(), own);
    assert_eq!(
        color(&project, "region"),
        project.palette.color(Role::Record)
    );
    assert_eq!(project.problems(), []);

    project.colors.insert("col_unknown".into(), own);
    project.colors.insert("timesel_drawmode".into(), own);
    let problems = project.problems();
    let wrong: Vec<&str> = problems
        .iter()
        .map(|known| known.subject.as_str())
        .collect();
    assert_eq!(wrong, ["col_unknown", "timesel_drawmode"]);
    assert!(
        problems
            .iter()
            .all(|known| known.fault == Fault::UnknownColor)
    );
}

#[test]
fn text_is_readable_on_dark_and_light_palettes() {
    const READABLE: f32 = 4.5;
    for (name, project) in [("тёмная", Project::starter()), ("светлая", light())] {
        for (text, ground) in [
            ("col_main_text", "col_main_bg"),
            ("col_main_text", "col_main_editbk"),
            ("col_main_text2", "col_main_bg2"),
            ("genlist_fg", "genlist_bg"),
            ("genlist_selfg", "genlist_selbg"),
            ("genlist_seliafg", "genlist_seliabg"),
            ("docker_text_sel", "docker_selface"),
            ("col_tcp_text", "col_seltrack2"),
            ("col_tcp_textsel", "col_seltrack"),
            ("col_tl_fg", "col_tl_bg"),
            ("col_trans_fg", "col_trans_bg"),
            ("col_mi_label", "col_mi_bg"),
            ("col_mi_label_sel", "col_tr1_itembgsel"),
            ("track_lanesolo_text", "track_lanesolo_tabcol"),
            ("region_lane_text", "region_lane_bg"),
            ("midieditorlist_fg", "midieditorlist_bg"),
            ("midieditorlist_selfg2", "midieditorlist_selbg2"),
        ] {
            let found = contrast(color(&project, text), color(&project, ground));
            assert!(found >= READABLE, "{name}: {text} на {ground} — {found:.1}");
        }
    }
}

#[test]
fn the_edge_of_the_wave_follows_the_wave_and_the_clip() {
    // Край сглаживает волну: его цвет всегда между ней и клипом.
    let mut project = Project::default();
    let red = Paint::solid(Color::new(0xe0, 0x20, 0x10));
    project.colors.insert("col_tr1_peaks".to_owned(), red);
    project.colors.insert("col_tr1_ps2".to_owned(), red);
    for (edge, wave, clip) in [
        ("col_peaksedge", "col_tr1_peaks", "col_mi_bg"),
        ("col_peaksedge2", "col_tr2_peaks", "col_mi_bg2"),
        ("col_peaksedgesel", "col_tr1_ps2", "col_tr1_itembgsel"),
        ("col_peaksedgesel2", "col_tr2_ps2", "col_tr2_itembgsel"),
    ] {
        let [edge, wave, clip] = [edge, wave, clip].map(|name| color(&project, name));
        assert_ne!(edge, wave);
        for (edge, wave, clip) in [
            (edge.r, wave.r, clip.r),
            (edge.g, wave.g, clip.g),
            (edge.b, wave.b, clip.b),
        ] {
            let (low, high) = (wave.min(clip), wave.max(clip));
            assert!(
                (low..=high).contains(&edge),
                "{edge} не между {low} и {high}"
            );
            assert!(
                edge.abs_diff(wave) <= edge.abs_diff(clip),
                "край ближе к волне"
            );
        }
    }
}

/// Насколько ряд белой клавиши отличается от ряда чёрной и насколько самая тонкая
/// линия сетки — от ряда под ней. Меньше — редактор MIDI сливается в одно пятно.
const ROWS_APART: f32 = 1.12;
const GRID_APART: f32 = 1.15;

#[test]
fn the_piano_roll_is_readable_on_dark_and_light_palettes() {
    for project in [Project::starter(), light()] {
        let [natural, sharp] = ["midi_trackbg1", "midi_trackbg2"].map(|key| color(&project, key));
        assert!(
            contrast(natural, sharp) >= ROWS_APART,
            "ряды клавиш: {}",
            contrast(natural, sharp)
        );
        let grid = ["midi_grid2", "midi_grid3", "midi_grid1"].map(|key| color(&project, key));
        for row in [natural, sharp] {
            let [measure, beat, fine] = grid.map(|line| contrast(line, row));
            assert!(fine >= GRID_APART, "тонкая линия сетки: {fine}");
            assert!(measure > beat && beat > fine, "{measure} {beat} {fine}");
        }
        let ruler = contrast(
            color(&project, "midi_rulerfg"),
            color(&project, "midi_rulerbg"),
        );
        assert!(ruler >= 4.5, "отметки линейки: {ruler}");
    }
}

/// Цветом нажатой клавиши REAPER проводит и линии между белыми клавишами: он
/// серый, между белой и чёрной клавишей, а не цвет акцента.
#[test]
fn the_lines_between_piano_keys_are_grey() {
    let project = Project::starter();
    let lines = color(&project, "midi_pkey3");
    let channels = [lines.r, lines.g, lines.b];
    let spread = channels.iter().max().unwrap() - channels.iter().min().unwrap();
    assert!(spread <= 8, "линии между клавишами цветные: {lines:?}");
    let [white, black] = ["midi_pkey1", "midi_pkey2"].map(|key| luminance(color(&project, key)));
    assert!(luminance(lines) < white && luminance(lines) > black);
}
