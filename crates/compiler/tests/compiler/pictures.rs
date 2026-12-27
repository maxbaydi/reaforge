//! Картинка в любом месте панели: свой элемент с рисунком, но без действия.
//!
//! Проверено на REAPER 7.84: такая картинка рисуется целиком, мышь её не
//! замечает, а цвет фона подкрашивает её вместе с тем, что под ней.

use compiler::Compiler;
use project::Project;
use serde_json::{Value, json};

fn project(custom: Value, props: Value) -> Project {
    let mut own = json!({"x": 4, "y": 4, "width": 60, "height": 20});
    let props = props.as_object().expect("свойства").clone();
    own.as_object_mut().expect("свойства").extend(props);
    let document = json!({
        "format": 1,
        "name": "Проба",
        "panels": {"mixer": {
            "props": {"width": 84, "height": 400, "min-width": 40, "min-height": 100},
            "elements": [{"id": "custom.wood", "custom": custom, "props": own}],
        }},
    });
    Project::from_json(&document.to_string()).expect("проба читается")
}

fn layout(project: &Project) -> String {
    let compiler = Compiler::new(project).expect("проект без ошибок");
    compiler.theme().layout
}

/// Объявление элемента.
fn declaration(layout: &str) -> &str {
    let mut lines = layout.lines();
    lines
        .find(|line| line.starts_with("custom mcp.custom.wood"))
        .expect("элемент объявлен")
}

#[test]
fn a_picture_is_an_element_without_an_action() {
    let project = project(json!({"picture": true}), json!({}));
    let layout = layout(&project);
    assert_eq!(
        declaration(&layout),
        r#"custom mcp.custom.wood "" 0 "" mcp_custom_wood"#
    );
    assert!(!layout.contains("mcp.custom.wood.color"), "не подкрашена");
}

#[test]
fn a_label_may_have_a_picture_under_it() {
    let project = project(
        json!({"picture": true, "text": "Inserts"}),
        json!({"color": "#102030"}),
    );
    let layout = layout(&project);
    assert_eq!(
        declaration(&layout),
        r#"custom mcp.custom.wood "Inserts" 0 "" mcp_custom_wood"#
    );
    assert!(layout.contains("set mcp.custom.wood.color [16 32 48 255]"));
}

#[test]
fn the_track_colors_the_picture() {
    let project = project(json!({"picture": true}), json!({"background": "track"}));
    let color = "set mcp.custom.wood.color \
        [0 0 0 0 trackcolor_r trackcolor_g trackcolor_b 255]";
    let layout = layout(&project);
    assert!(layout.contains(color), "{layout}");
}

#[test]
fn a_button_stays_a_button() {
    let project = project(json!({"picture": true, "action": "40605"}), json!({}));
    let layout = layout(&project);
    assert_eq!(
        declaration(&layout),
        r#"custom mcp.custom.wood "" "40605" "" mcp_custom_wood"#
    );
    let design = &project.panels[&catalog::Panel::Mixer];
    assert!(design.elements[0].is_button() && !design.elements[0].is_picture());
}

#[test]
fn a_backdrop_and_a_label_have_no_picture() {
    let project = project(json!({"text": "Inserts"}), json!({}));
    assert_eq!(
        declaration(&layout(&project)),
        r#"custom mcp.custom.wood "Inserts""#
    );
}

#[test]
fn only_a_picture_is_marked_in_the_file() {
    let marked = project(json!({"picture": true}), json!({}));
    let text = marked.to_json();
    assert!(text.contains(r#""picture": true"#), "{text}");
    assert_eq!(Project::from_json(&text).expect("читается"), marked);
    let label = project(json!({"text": "Inserts"}), json!({}));
    assert!(!label.to_json().contains("picture"));
}
