//! Цифры шкалы рядом с индикатором.
//!
//! Сам REAPER пишет цифры только внутри индикатора. Рядом с ним их ставит
//! тема: своими надписями, которые держатся за место индикатора.

use crate::common::View;
use catalog::Panel;
use compiler::Compiler;
use project::{Project, Role, Scale};
use serde_json::{Value, json};

/// Полоса микшера: индикатор высотой 204 — по три пикселя на децибел.
const SIZE: (f32, f32) = (84.0, 400.0);
const LEFT: f32 = -1.0;
const RIGHT: f32 = 1.0;

fn meter(extra: Value) -> Value {
    let mut props = json!({
        "x": 20, "y": 100, "width": 12, "height": 204, "anchor-bottom": 1,
    });
    let extra = extra.as_object().expect("свойства").clone();
    props.as_object_mut().expect("свойства").extend(extra);
    json!({"id": "meter", "props": props})
}

fn project(meter: Value) -> Project {
    let document = json!({
        "format": 1,
        "name": "Проба",
        "fonts": [{"face": "Inter", "size": 11}, {"face": "Inter", "size": 8}],
        "panels": {"mixer": {
            "props": {"width": 84, "height": 400, "min-width": 40, "min-height": 100},
            "elements": [
                {"id": "mute", "props": {"x": 40, "y": 4, "width": 20, "height": 20}},
                meter,
            ],
        }},
    });
    Project::from_json(&document.to_string()).expect("проба читается")
}

fn beside(side: f32) -> Project {
    project(meter(
        json!({"marks": side, "marks-width": 14, "font": 2, "color": "text"}),
    ))
}

fn view(project: &Project, size: (f32, f32)) -> View {
    View::on(project, Panel::Mixer, None, Scale::Normal, size, &[])
}

fn mark(index: usize) -> String {
    format!("custom.rf_mark_meter_{index}")
}

fn theme_text(project: &Project) -> String {
    let compiler = Compiler::new(project).expect("проект без ошибок");
    compiler.theme().layout
}

#[test]
fn numbers_stand_beside_the_meter_at_their_levels() {
    let project = beside(LEFT);
    let view = view(&project, SIZE);
    // Шрифт размера 8 — строка высотой 10. Ноль в 18 пикселях от верха шкалы.
    assert_eq!(view.area(&mark(0)), Some([4.0, 95.0, 18.0, 105.0]), "+6");
    assert_eq!(view.area(&mark(1)), Some([4.0, 113.0, 18.0, 123.0]), "0");
    assert_eq!(view.area(&mark(3)), Some([4.0, 149.0, 18.0, 159.0]), "−12");
    assert_eq!(view.area(&mark(7)), Some([4.0, 293.0, 18.0, 303.0]), "−60");
    assert_eq!(view.area(&mark(8)), None, "отметок восемь");
    let text = theme_text(&project);
    for (index, level) in ["6", "0", "-6", "-12", "-24", "-36", "-48", "-60"]
        .iter()
        .enumerate()
    {
        let line = format!("custom mcp.{} \"{level}\"\n", mark(index));
        assert!(text.contains(&line), "{line}");
    }
}

#[test]
fn numbers_follow_the_meter_when_the_panel_grows() {
    let project = beside(LEFT);
    // Индикатор вырос на 68: теперь четыре пикселя на децибел.
    let view = view(&project, (84.0, 468.0));
    assert_eq!(view.area("meter"), Some([20.0, 100.0, 32.0, 372.0]));
    assert_eq!(view.area(&mark(0)), Some([4.0, 95.0, 18.0, 105.0]));
    assert_eq!(view.area(&mark(1)), Some([4.0, 119.0, 18.0, 129.0]));
    assert_eq!(view.area(&mark(7)), Some([4.0, 359.0, 18.0, 369.0]));
}

#[test]
fn numbers_can_stand_to_the_right() {
    let project = beside(RIGHT);
    let view = view(&project, SIZE);
    assert_eq!(view.area(&mark(1)), Some([34.0, 113.0, 48.0, 123.0]));
    let align = |project: &Project| {
        let view = View::on(project, Panel::Mixer, None, Scale::Normal, SIZE, &[]);
        view.value(&format!("mcp.{}.margin", mark(1)))
            .expect("отступы")[4]
    };
    // Цифры прижаты к индикатору.
    assert_eq!(align(&project), 0.0);
    assert_eq!(align(&beside(LEFT)), 1.0);
}

#[test]
fn numbers_take_the_color_and_font_of_the_meter() {
    let project = beside(LEFT);
    let view = view(&project, SIZE);
    let color = view.value(&format!("mcp.{}.color", mark(2))).expect("цвет");
    let expected = project
        .palette
        .rgba(project::Paint::role(Role::Text))
        .unwrap();
    assert_eq!(color[..4], expected.map(f32::from));
    let font = view.value(&format!("mcp.{}.font", mark(2))).expect("шрифт");
    assert_eq!(font[0], 2.0);
    // Самому индикатору REAPER шрифта и цвета текста не знает.
    let text = theme_text(&project);
    assert!(!text.contains("mcp.meter.font") && !text.contains("mcp.meter.color"));
    assert!(!text.contains("marks"));
}

#[test]
fn a_low_meter_keeps_only_the_numbers_that_fit() {
    let project = beside(LEFT);
    // Индикатор высотой 84: по шесть децибел цифры слиплись бы.
    let low = view(&project, (84.0, 280.0));
    let shown = |view: &View| -> Vec<usize> {
        (0..8)
            .filter(|index| view.area(&mark(*index)).is_some())
            .collect()
    };
    assert_eq!(shown(&low), [1, 3, 4, 5, 6, 7], "без +6 и −6");
    assert_eq!(shown(&view(&project, SIZE)), [0, 1, 2, 3, 4, 5, 6, 7]);
    // Высотой 44 не помещается ничего.
    assert_eq!(shown(&view(&project, (84.0, 240.0))), [] as [usize; 0]);
}

#[test]
fn a_hidden_meter_has_no_numbers() {
    let hidden = project(meter(json!({"marks": LEFT, "visible": false})));
    let view = view(&hidden, SIZE);
    assert_eq!(view.area("meter"), None);
    assert!((0..8).all(|index| view.area(&mark(index)).is_none()));
}

#[test]
fn a_rule_can_take_the_numbers_away() {
    let mut meter = meter(json!({"marks": LEFT, "marks-width": 14}));
    meter["rules"] = json!([{"when": [{"width": ["<", 70.0]}], "set": {"marks": 0}}]);
    let project = project(meter);
    let shown = |width: f32| view(&project, (width, 400.0)).area(&mark(1)).is_some();
    assert!(shown(84.0));
    assert!(!shown(60.0), "в узкой полосе цифрам нет места");
}

#[test]
fn numbers_grow_with_the_display_scale() {
    let project = beside(LEFT);
    let view = View::on(
        &project,
        Panel::Mixer,
        None,
        Scale::Large,
        (126.0, 600.0),
        &[],
    );
    assert_eq!(view.area("meter"), Some([30.0, 150.0, 48.0, 456.0]));
    // Место под цифры 21, зазор 3, строка 15; ноль в 27 пикселях от верха.
    // Середина строки пришлась между пикселями: место — целые пиксели.
    assert_eq!(view.area(&mark(1)), Some([6.0, 170.0, 27.0, 185.0]));
    // Мелкие отметки появляются с высоты 153, а не 102.
    let low = View::on(
        &project,
        Panel::Mixer,
        None,
        Scale::Large,
        (126.0, 440.0),
        &[],
    );
    assert_eq!(low.area("meter"), Some([30.0, 150.0, 48.0, 296.0]));
    assert!(low.area(&mark(0)).is_none() && low.area(&mark(1)).is_some());
}

#[test]
fn numbers_lie_right_above_the_meter() {
    let text = theme_text(&beside(LEFT));
    let raised = |name: &str| text.find(&format!("front mcp.{name}\n")).expect("слой");
    assert!(raised("meter") < raised(&mark(0)) && raised(&mark(7)) < raised("mute"));
}

#[test]
fn a_meter_has_no_numbers_beside_unless_asked() {
    let plain = project(meter(json!({})));
    assert!(!theme_text(&plain).contains("rf_mark"));
    let off = project(meter(json!({"marks": 0, "marks-width": 14})));
    assert!(!theme_text(&off).contains("rf_mark"));
}

/// У мастера в микшере под шкалой стоит строка RMS высотой 12: шкала короче
/// самого индикатора.
#[test]
fn the_scale_of_the_master_ends_above_the_rms_row() {
    let document = json!({
        "format": 1, "name": "Проба",
        "fonts": [{"face": "Inter", "size": 11}, {"face": "Inter", "size": 8}],
        "panels": {"master-mixer": {
            "props": {"width": 100, "height": 400, "min-width": 40, "min-height": 100},
            "elements": [{"id": "meter", "props": {
                "x": 20, "y": 100, "width": 14, "height": 216, "anchor-bottom": 1,
                "marks": LEFT, "marks-width": 14, "font": 2,
            }}],
        }},
    });
    let project = Project::from_json(&document.to_string()).expect("проба читается");
    let size = |height: f32| {
        View::on(
            &project,
            Panel::MasterMixer,
            None,
            Scale::Normal,
            (100.0, height),
            &[],
        )
    };
    // Шкала высотой 204, как у полосы: те же места.
    assert_eq!(size(400.0).area(&mark(1)), Some([4.0, 113.0, 18.0, 123.0]));
    assert_eq!(size(400.0).area(&mark(7)), Some([4.0, 293.0, 18.0, 303.0]));
    assert_eq!(size(468.0).area(&mark(7)), Some([4.0, 359.0, 18.0, 369.0]));
}

#[test]
fn numbers_work_on_the_track_panel_too() {
    let document = json!({
        "format": 1, "name": "Проба",
        "panels": {"track": {
            "props": {"width": 300, "height": 150, "min-width": 100, "min-height": 20},
            "elements": [{"id": "meter", "props": {
                "x": 270, "y": 7, "width": 10, "height": 136, "anchor-left": 1, "anchor-right": 1,
                "anchor-bottom": 1, "marks": RIGHT, "marks-width": 12,
            }}],
        }},
    });
    let project = Project::from_json(&document.to_string()).expect("проба читается");
    let view = View::new(&project, (400.0, 150.0));
    // Без своего шрифта строка рассчитана на размер 11: высота 14.
    assert_eq!(
        view.area("custom.rf_mark_meter_1"),
        Some([382.0, 12.0, 394.0, 26.0])
    );
}
