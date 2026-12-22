//! Шрифты окна REAPER: линейка, названия клипов, подписи и время.

use catalog::{Panel, Property};
use compiler::Compiler;
use project::{Project, Value};
use theme_io::Font;

fn line<'a>(text: &'a str, key: &str) -> &'a str {
    let prefix = format!("{key}=");
    let found = text.lines().find_map(|line| line.strip_prefix(&prefix));
    found.unwrap_or_else(|| panic!("в файле цветов нет {key}"))
}

fn colors(project: &Project) -> String {
    Compiler::new(project).unwrap().theme().colors
}

fn georgia(size: u16) -> Font {
    Font {
        face: "Georgia".into(),
        size,
        weight: 400,
        italic: false,
    }
}

#[test]
fn the_window_is_written_in_the_font_of_the_theme() {
    let mut project = Project::starter();
    project.fonts[0] = georgia(11);
    let text = colors(&project);
    // Размеры — как у стандартной темы REAPER при основном шрифте 11.
    for (key, size) in [
        ("lb_font", 11),
        ("lb_font2", 13),
        ("tl_font", 12),
        ("mi_font", 11),
    ] {
        assert_eq!(line(&text, key), georgia(size).encode(), "{key}");
    }
}

#[test]
fn the_time_display_takes_only_the_face() {
    // Размер времени REAPER подбирает сам, поэтому особого шрифта у него нет.
    let mut project = Project::starter();
    project.fonts[0] = georgia(11);
    assert_eq!(line(&colors(&project), "trans_font"), georgia(11).encode());
    let design = project.panels.get_mut(&Panel::Transport).unwrap();
    let status = design
        .elements
        .iter_mut()
        .find(|known| known.id == "status");
    let props = &mut status.unwrap().style.props;
    props.insert(Property::Font, Value::Number(2.0));
    assert_ne!(project.problems(), [], "шрифта у времени нет");
}
