//! Накладки фейдера с заливкой.
//!
//! Заливка — выступ движка, и REAPER его не обрезает: от начала полосы до края
//! панели он лёг бы поверх фона. Тема закрывает это место накладками, которые
//! повторяют фон панели и её окраску в цвет трека.

use crate::common::View;
use catalog::Panel;
use compiler::Compiler;
use project::{FaderSkin, Paint, Picture, Project, Role, Scale, Shape, Skin};
use serde_json::{Value, json};

const LOOK: &str = "Полоса";
const SIZE: (f32, f32) = (300.0, 72.0);
const WIDE: (f32, f32) = (500.0, 110.0);
const COLORED: [(&str, f32); 4] = [
    ("trackcolor_valid", 1.0),
    ("trackcolor_r", 200.0),
    ("trackcolor_g", 40.0),
    ("trackcolor_b", 90.0),
];

fn underlay(id: &str, size: (u32, u32), paints: &[(&str, &[&str])]) -> Value {
    let rule = |(paint, flags): &(&str, &[&str])| {
        let when: Vec<Value> = flags
            .iter()
            .map(|flag| json!({"flag": [flag, true]}))
            .collect();
        json!({"when": when, "set": {"visible": true, "background": paint}})
    };
    json!({
        "id": id, "custom": {},
        "props": {
            "visible": false, "width": size.0, "height": size.1,
            "anchor-right": 1, "anchor-bottom": 1, "background": "#00000000",
        },
        "rules": paints.iter().map(rule).collect::<Vec<Value>>(),
    })
}

fn track(volume: Value) -> Value {
    json!({
        "props": {"width": 300, "height": 72, "min-width": 100, "min-height": 20},
        "elements": [
            {"id": "custom.stripe", "custom": {},
             "props": {"width": 6, "height": 72, "anchor-bottom": 1, "background": "control"}},
            {"id": "mute", "props": {"x": 40, "y": 4, "width": 20, "height": 20}},
            volume,
            {"id": "custom.line", "custom": {},
             "props": {"y": 71, "width": 300, "height": 1, "anchor-top": 1, "anchor-right": 1,
                       "anchor-bottom": 1, "background": "line"}},
            underlay("custom.tint", (300, 72), &[("track/4d", &["colored"]), ("track/9e", &["colored", "selected"])]),
            underlay("custom.shade", (300, 72), &[("#00000099", &["colored"])]),
        ],
    })
}

fn volume() -> Value {
    json!({"id": "volume", "props": {
        "x": 40, "y": 30, "width": 120, "height": 10,
        "anchor-left": 0.5, "anchor-right": 1, "anchor-top": 0.5, "anchor-bottom": 0.5, "knob": -1,
    }})
}

fn project(panels: Value, filled: bool) -> Project {
    let document = json!({"format": 1, "name": "Проба", "panels": panels});
    let mut project = Project::from_json(&document.to_string()).expect("проба читается");
    let skin = FaderSkin {
        filled,
        ..FaderSkin::default()
    };
    project.art.skins.push(Skin {
        id: LOOK.into(),
        shape: Shape::Fader(skin),
    });
    for image in [
        "tcp_volthumb",
        "tcp_volthumb_vert",
        "mcp_volthumb",
        "mcp_volthumb_horz",
    ] {
        let picture = Picture {
            skin: Some(LOOK.into()),
            ..Picture::default()
        };
        project.art.images.insert(image.into(), picture);
    }
    project
}

fn filled() -> Project {
    project(json!({"track": track(volume())}), true)
}

fn theme_text(project: &Project) -> String {
    Compiler::new(project).unwrap().theme().layout
}

fn cover(layer: usize) -> String {
    format!("custom.rf_cover_volume_{layer}")
}

fn view(project: &Project, size: (f32, f32), state: &[(&str, f32)]) -> View {
    View::with(project, None, Scale::Normal, size, state)
}

fn rgba(project: &Project, role: Role) -> Vec<f32> {
    let color = project
        .palette
        .rgba(Paint::role(role))
        .expect("цвет палитры");
    color.iter().map(|part| f32::from(*part)).collect()
}

#[test]
fn covers_reach_from_the_panel_edge_to_the_fader() {
    let project = filled();
    for size in [SIZE, WIDE] {
        let view = view(&project, size, &COLORED);
        let [left, top, _, bottom] = view.area("volume").expect("громкость на панели");
        assert!(
            left > 40.0 || size == SIZE,
            "фейдер сдвигается вместе с панелью"
        );
        for layer in 0..3 {
            assert_eq!(
                view.area(&cover(layer)),
                Some([0.0, top, left, bottom]),
                "{size:?}, слой {layer}"
            );
        }
    }
}

#[test]
fn covers_lie_right_above_the_fader() {
    let raised: Vec<String> = theme_text(&filled())
        .lines()
        .filter_map(|line| line.strip_prefix("front tcp."))
        .map(str::to_owned)
        .collect();
    // Снизу вверх: фон панели, затемнение, цвет трека — как под самим фейдером.
    let expected = [
        "custom.shade",
        "custom.tint",
        "custom.line",
        "volume",
        "custom.rf_cover_volume_in0",
        "custom.rf_cover_volume_in1",
        &cover(0),
        &cover(1),
        &cover(2),
        "mute",
        "custom.stripe",
    ];
    assert_eq!(raised, expected);
}

#[test]
fn covers_repeat_the_panel_and_its_tint() {
    let project = filled();
    let color = |layer: usize, state: &[(&str, f32)]| {
        let name = format!("tcp.{}.color", cover(layer));
        view(&project, SIZE, state)
            .value(&name)
            .expect("цвет накладки")[4..]
            .to_vec()
    };
    let selected = [COLORED.as_slice(), &[("track_selected", 1.0)]].concat();
    assert_eq!(color(0, &[]), rgba(&project, Role::Panel));
    assert_eq!(
        color(0, &[("track_selected", 1.0)]),
        rgba(&project, Role::Selected)
    );
    assert_eq!(color(1, &COLORED), [0.0, 0.0, 0.0, 153.0], "затемнение");
    assert_eq!(color(2, &COLORED), [200.0, 40.0, 90.0, 77.0], "цвет трека");
    assert_eq!(
        color(2, &selected),
        [200.0, 40.0, 90.0, 158.0],
        "у выделенного"
    );
}

#[test]
fn a_cover_is_hidden_together_with_its_underlay() {
    let project = filled();
    let plain = view(&project, SIZE, &[]);
    // У трека без цвета подложек нет — нет и их повторов. Фон закрыт всегда.
    assert!(plain.area(&cover(0)).is_some());
    assert_eq!(plain.area(&cover(1)), None);
    assert_eq!(plain.area(&cover(2)), None);
}

#[test]
fn only_underlays_of_the_whole_panel_are_repeated() {
    let text = theme_text(&filled());
    let declared = |name: &str| text.contains(&format!("custom tcp.{name} \"\"\n"));
    assert!((0..3).all(|layer| declared(&cover(layer))), "{text}");
    // Линия внизу панели лежит под фейдером, но место перед ним не занимает.
    assert!(!declared(&cover(3)));
}

/// Вложенный трек REAPER сдвигает вправо, а место слева закрашивает сам: фоном
/// панели и затенением отступа. Заливка выступает и туда.
#[test]
fn the_indent_of_a_nested_track_is_covered_too() {
    let project = filled();
    let indent = |layer: usize| format!("custom.rf_cover_volume_in{layer}");
    let view = view(&project, SIZE, &[("track_selected", 1.0)]);
    let [_, top, _, bottom] = view.area("volume").expect("громкость на панели");
    for layer in 0..2 {
        let [left, up, right, down] = view.area(&indent(layer)).expect("накладка отступа");
        assert!(left <= -1000.0, "накладка тянется до края окна: {left}");
        assert_eq!([up, right, down], [top, 0.0, bottom]);
    }
    let color = |layer: usize| {
        let name = format!("tcp.{}.color", indent(layer));
        view.value(&name).expect("цвет накладки")[4..].to_vec()
    };
    assert_eq!(color(0), rgba(&project, Role::Selected), "фон панели");
    let shade = project.palette.rgba(project.settings.folder_shade).unwrap();
    assert_eq!(color(1), shade.map(f32::from), "затенение отступа");
    // Над фейдером они лежат вместе с остальными накладками.
    let text = theme_text(&project);
    let raised = |name: &str| text.find(&format!("front tcp.{name}\n")).expect("слой");
    assert!(raised("volume") < raised(&indent(0)) && raised(&indent(1)) < raised("mute"));
}

#[test]
fn a_plain_fader_needs_no_covers() {
    let plain = project(json!({"track": track(volume())}), false);
    assert!(!theme_text(&plain).contains("rf_cover"));
    // Ручке заливка не положена: выступа у неё нет.
    let knob =
        json!({"id": "volume", "props": {"x": 40, "y": 30, "width": 20, "height": 20, "knob": 1}});
    let knob = project(json!({"track": track(knob)}), true);
    assert!(!theme_text(&knob).contains("rf_cover"));
}

#[test]
fn a_hidden_fader_has_no_cover() {
    let mut volume = volume();
    volume["rules"] = json!([{"when": [{"width": ["<", 200.0]}], "set": {"visible": false}}]);
    let project = project(json!({"track": track(volume)}), true);
    let narrow = view(&project, (150.0, 72.0), &COLORED);
    assert_eq!(narrow.area("volume"), None);
    assert!((0..3).all(|layer| narrow.area(&cover(layer)).is_none()));
}

#[test]
fn covers_follow_the_fader_in_every_scale() {
    let project = filled();
    let view = View::with(&project, None, Scale::Double, (600.0, 144.0), &COLORED);
    let [left, top, _, bottom] = view.area("volume").expect("громкость на панели");
    assert_eq!(view.area(&cover(2)), Some([0.0, top, left, bottom]));
    let text = theme_text(&project);
    let layouts = text.matches(&format!("set tcp.{} ", cover(0))).count();
    // Место накладки записано в основной раскладке и в каждом масштабе.
    assert_eq!(layouts, Scale::ALL.len(), "{text}");
}

#[test]
fn in_the_mixer_covers_lie_below_an_upright_fader() {
    let strip = json!({
        "props": {"width": 60, "height": 300, "min-width": 40, "min-height": 100},
        "elements": [
            {"id": "volume", "props": {
                "x": 20, "y": 80, "width": 20, "height": 150, "anchor-bottom": 1, "knob": -1,
            }},
            underlay("custom.tint", (60, 300), &[("track/4d", &["colored"])]),
        ],
    });
    let project = project(json!({"mixer": strip}), true);
    for size in [(60.0, 300.0), (90.0, 420.0)] {
        let view = View::on(&project, Panel::Mixer, None, Scale::Normal, size, &COLORED);
        let [left, _, right, bottom] = view.area("volume").expect("громкость в полосе");
        for layer in 0..2 {
            assert_eq!(
                view.area(&cover(layer)),
                Some([left, bottom, right, size.1]),
                "{size:?}, слой {layer}"
            );
        }
    }
    // У полос микшера отступа сбоку нет.
    assert!(!theme_text(&project).contains("rf_cover_volume_in"));
}
