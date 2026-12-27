//! Сборка элементов, правил, макетов и масштабов.

use crate::common::{View, track_project};
use compiler::Compiler;
use project::{Fault, Project, Scale};
use serde_json::{Value, json};
use walter::Program;

const SIZE: (f32, f32) = (300.0, 72.0);

fn design(elements: Value) -> Value {
    json!({
        "layouts": ["Узкий"],
        "props": {"width": 300, "height": 72, "min-width": 100, "min-height": 20},
        "elements": elements,
    })
}

fn project(elements: Value) -> Project {
    track_project(design(elements))
}

fn theme_text(project: &Project) -> String {
    Compiler::new(project).unwrap().theme().layout
}

#[test]
fn places_an_element_and_follows_the_panel() {
    let project = project(json!([
        {"id": "mute", "props": {"x": 270, "y": 4, "width": 20, "height": 20,
                                 "anchor-left": 1, "anchor-right": 1}},
    ]));
    let at = |width| View::new(&project, (width, 72.0)).area("mute");
    assert_eq!(at(300.0), Some([270.0, 4.0, 290.0, 24.0]));
    assert_eq!(at(400.0), Some([370.0, 4.0, 390.0, 24.0]));
    let view = View::new(&project, SIZE);
    assert_eq!(
        view.value("tcp.size").unwrap()[..4],
        [300.0, 72.0, 100.0, 20.0]
    );
    // Чего в проекте нет, того нет и на панели.
    assert_eq!(view.area("solo"), None);
}

#[test]
fn clips_take_the_color_of_their_track() {
    let text = theme_text(&project(json!([])));
    let line = text.lines().find_map(|line| line.strip_prefix("tinttcp "));
    let bits: u32 = line.unwrap().parse().unwrap();
    // Проверено в REAPER 7.84: 8 — цвет трека, 32 — клипа, 256 — дубля.
    for bit in [8, 32, 256] {
        assert_eq!(bits & bit, bit, "клип не получит цвет: нет бита {bit}");
    }
    // 1 и 2 красят название и панель, а их тема красит сама.
    assert_eq!(bits & 3, 0);
}

#[test]
fn later_rules_win_and_touch_only_their_properties() {
    let project = project(json!([
        {"id": "mute", "props": {"x": 4, "y": 4, "width": 20, "height": 20}, "rules": [
            {"when": [{"height": ["<", 60]}], "set": {"y": 1, "height": 16}},
            {"when": [{"width": ["<", 200]}, {"height": ["<", 60]}], "set": {"x": 0}},
            {"when": [{"height": ["<", 30]}], "set": {"height": 10}},
        ]},
    ]));
    let at = |width, height| View::new(&project, (width, height)).area("mute").unwrap();
    assert_eq!(at(300.0, 72.0), [4.0, 4.0, 24.0, 24.0]);
    assert_eq!(at(300.0, 50.0), [4.0, 1.0, 24.0, 17.0]);
    assert_eq!(at(150.0, 50.0), [0.0, 1.0, 20.0, 17.0]);
    assert_eq!(at(150.0, 72.0), [4.0, 4.0, 24.0, 24.0], "нужны оба условия");
    assert_eq!(at(300.0, 24.0), [4.0, 1.0, 24.0, 11.0]);
}

#[test]
fn an_element_can_be_hidden_and_shown_again() {
    let project = project(json!([
        {"id": "mute", "props": {"width": 20, "height": 20}, "rules": [
            {"when": [{"height": ["<", 40]}], "set": {"visible": false}},
            {"when": [{"flag": ["selected", true]}], "set": {"visible": true}},
            {"when": [{"flag": ["armed", false]}, {"parameter": ["compact", ">=", 1]}],
             "set": {"visible": false}},
        ]},
        {"id": "solo", "props": {"width": 20, "height": 20, "visible": false}},
    ]));
    let shown = |height, state: &[(&str, f32)]| {
        let view = View::with(&project, None, Scale::Normal, (300.0, height), state);
        assert_eq!(view.area("solo"), None);
        view.area("mute").is_some()
    };
    assert!(shown(72.0, &[]) && !shown(30.0, &[]));
    assert!(shown(30.0, &[("track_selected", 1.0)]));
    // Выключенное состояние — тоже условие.
    assert!(!shown(72.0, &[("compact", 1.0)]));
    assert!(shown(72.0, &[("compact", 1.0), ("recarm", 1.0)]));
}

#[test]
fn colors_fonts_and_margins_reach_walter() {
    let project = project(json!([
        {"id": "label", "props": {
            "width": 100, "height": 20, "font": 2, "color": "#ff8000", "background": "#00000040",
            "margin-left": 4, "align": 0.5,
         }, "rules": [
            {"when": [{"flag": ["colored", true]}], "set": {"background": "track/80"}},
        ]},
    ]));
    let colored = [
        ("trackcolor_valid", 1.0),
        ("trackcolor_r", 10.0),
        ("trackcolor_g", 20.0),
        ("trackcolor_b", 30.0),
    ];
    let color = |state: &[(&str, f32)]| {
        let view = View::with(&project, None, Scale::Normal, SIZE, state);
        view.value("tcp.label.color").unwrap()
    };
    assert_eq!(color(&[]), [255.0, 128.0, 0.0, 255.0, 0.0, 0.0, 0.0, 64.0]);
    assert_eq!(
        color(&colored),
        [255.0, 128.0, 0.0, 255.0, 10.0, 20.0, 30.0, 128.0]
    );
    let view = View::new(&project, SIZE);
    assert_eq!(view.value("tcp.label.font").unwrap()[0], 2.0);
    assert_eq!(
        view.value("tcp.label.margin").unwrap()[..5],
        [4.0, 0.0, 0.0, 0.0, 0.5]
    );
}

/// Заливку с нулевой непрозрачностью REAPER рисует сплошной, если цвет не чёрный:
/// пустое место на панели превращалось в серый прямоугольник.
#[test]
fn a_fully_transparent_fill_is_written_as_no_color() {
    let project = project(json!([
        {"id": "label", "props": {
            "width": 100, "height": 20, "color": "#ff8000", "background": "panel/00",
         }, "rules": [
            {"when": [{"flag": ["colored", true]}], "set": {"background": "track/00"}},
            {"when": [{"flag": ["selected", true]}], "set": {"background": "#40506000"}},
        ]},
    ]));
    let background = |state: &[(&str, f32)]| {
        let view = View::with(&project, None, Scale::Normal, SIZE, state);
        view.value("tcp.label.color").unwrap()[4..].to_vec()
    };
    let colored = [
        ("trackcolor_valid", 1.0),
        ("trackcolor_r", 10.0),
        ("trackcolor_g", 20.0),
        ("trackcolor_b", 30.0),
    ];
    assert_eq!(background(&[]), [0.0; 4], "цвет из палитры");
    assert_eq!(background(&colored), [0.0; 4], "цвет трека");
    assert_eq!(
        background(&[("track_selected", 1.0)]),
        [0.0; 4],
        "свой цвет"
    );
}

/// Почти прозрачная заливка остаётся собой: обнуляется только совсем невидимая.
#[test]
fn a_faint_fill_keeps_its_color() {
    let project = project(json!([
        {"id": "label", "props": {
            "width": 100, "height": 20, "color": "#ff8000", "background": "#40506001",
         }},
    ]));
    let view = View::new(&project, SIZE);
    assert_eq!(
        view.value("tcp.label.color").unwrap()[4..],
        [64.0, 80.0, 96.0, 1.0]
    );
}

#[test]
fn a_layout_differs_only_by_its_rules() {
    let project = project(json!([
        {"id": "mute", "props": {"x": 4, "width": 20, "height": 20}, "rules": [
            {"when": [{"layout": "Узкий"}], "set": {"x": 0}},
            {"when": [{"layout": "Узкий"}, {"height": ["<", 40]}], "set": {"width": 10}},
        ]},
    ]));
    let at = |layout, height| {
        View::with(&project, layout, Scale::Normal, (300.0, height), &[])
            .area("mute")
            .unwrap()
    };
    assert_eq!(at(None, 30.0), [4.0, 0.0, 24.0, 20.0]);
    assert_eq!(at(Some("Узкий"), 72.0), [0.0, 0.0, 20.0, 20.0]);
    assert_eq!(at(Some("Узкий"), 30.0), [0.0, 0.0, 10.0, 20.0]);
}

/// Правило, которое меняет размер панели, для элементов ничем не отличается от
/// перетаскивания её края: прижатые едут следом, растянутые сжимаются.
#[test]
fn elements_follow_a_panel_resized_by_a_rule() {
    let project = track_project(json!({
        "layouts": ["Узкий"],
        "props": {"width": 300, "height": 72},
        "rules": [{"when": [{"layout": "Узкий"}], "set": {"width": 200}}],
        "elements": [
            {"id": "mute", "props": {"x": 270, "width": 20, "height": 20,
                                     "anchor-left": 1, "anchor-right": 1}},
            {"id": "label", "props": {"x": 10, "width": 100, "height": 20, "anchor-right": 1}},
            {"id": "solo", "props": {"x": 40, "width": 20, "height": 20}},
            {"id": "fx", "props": {"width": 20, "height": 20, "grow": 1}},
        ],
        "groups": [{"id": "ряд", "flow": "row", "items": ["fx"],
                    "props": {"x": 0, "y": 30, "width": 300, "height": 20, "anchor-right": 1}}],
    }));
    let narrow = |width| View::with(&project, Some("Узкий"), Scale::Normal, (width, 72.0), &[]);
    let view = narrow(200.0);
    assert_eq!(view.value("tcp.size").unwrap()[0], 200.0);
    assert_eq!(view.area("mute"), Some([170.0, 0.0, 190.0, 20.0]));
    assert_eq!(view.area("label"), None, "сжалась до нуля");
    assert_eq!(narrow(250.0).area("label"), Some([10.0, 0.0, 60.0, 20.0]));
    assert_eq!(view.area("solo"), Some([40.0, 0.0, 60.0, 20.0]));
    assert_eq!(view.area("fx"), Some([0.0, 30.0, 200.0, 50.0]));
    assert_eq!(narrow(260.0).area("mute"), Some([230.0, 0.0, 250.0, 20.0]));
}

#[test]
fn scales_keep_neighbours_together() {
    let project = project(json!([
        {"id": "mute", "props": {"x": 3, "width": 21, "height": 21, "anchor-left": 0.5}},
        {"id": "solo", "props": {"x": 24, "width": 21, "height": 21, "anchor-left": 0.5},
         "rules": [{"when": [{"height": ["<", 40]}], "set": {"visible": false}}]},
        {"id": "label", "props": {"width": 9, "height": 9, "font": 1, "margin-left": 3}},
    ]));
    let view = |height| View::with(&project, None, Scale::Large, (450.0, height), &[]);
    let (mute, solo) = (
        view(108.0).area("mute").unwrap(),
        view(108.0).area("solo").unwrap(),
    );
    assert_eq!(mute[2], solo[0], "между кнопками нет щели");
    assert_eq!(solo[2] - solo[0], 32.0);
    // Порог высоты тоже растёт: 40 → 60.
    assert!(view(60.0).area("solo").is_some() && view(59.0).area("solo").is_none());
    let label = view(108.0).value("tcp.label.font").unwrap();
    assert_eq!(label[0], 6.0, "у каждого масштаба свои шрифты");
    let double = View::with(&project, None, Scale::Double, (600.0, 144.0), &[]);
    assert_eq!(double.area("mute"), Some([6.0, 0.0, 48.0, 42.0]));
    assert_eq!(double.value("tcp.label.margin").unwrap()[0], 6.0);
}

#[test]
fn the_theme_holds_every_layout_and_scale() {
    let project = project(json!([
        {"id": "mute", "props": {"width": 20, "height": 20}},
        {"id": "custom.logo", "custom": {"text": "Моя \"тема\"", "action": "40075"},
         "props": {"width": 60, "height": 10}},
    ]));
    let program = Program::parse(&theme_text(&project));
    assert_eq!(program.diagnostics(), []);
    let names: Vec<&str> = program.layouts().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["150%", "200%", "Узкий", "Узкий 150%", "Узкий 200%"]);
    assert_eq!(program.layout_for_scale("", 1.0), None);
    assert_eq!(program.layout_for_scale("", 1.5), Some("150%"));
    assert_eq!(program.layout_for_scale("Узкий", 2.0), Some("Узкий 200%"));
    assert_eq!(program.image_folder_for_scale(1.5), Some("150"));
    let images = |name| {
        program
            .layouts()
            .iter()
            .find(|l| l.name == name)
            .unwrap()
            .images
            .clone()
    };
    assert_eq!(images("Узкий 200%").as_deref(), Some("200"));
    assert_eq!(images("Узкий"), None);

    assert_eq!(program.params()[0].name, "compact");
    assert_eq!(program.params()[0].max, Some(2.0));
    let logo = program.custom("tcp.custom.logo").unwrap();
    assert_eq!(
        (logo.label.as_str(), logo.command.as_str()),
        ("Моя 'тема'", "40075")
    );
}

#[test]
fn the_first_element_is_raised_last() {
    let project = project(json!([
        {"id": "custom.top", "custom": {}, "props": {"width": 9, "height": 9}},
        {"id": "mute", "props": {"width": 20, "height": 20}},
        {"id": "label", "props": {"width": 90, "height": 20}},
    ]));
    // REAPER поднимает элементы по очереди: последний оказывается выше всех.
    let raised: Vec<String> = theme_text(&project)
        .lines()
        .filter_map(|line| line.strip_prefix("front "))
        .map(str::to_owned)
        .collect();
    assert_eq!(raised, ["tcp.label", "tcp.mute", "tcp.custom.top"]);
}

#[test]
fn the_color_file_holds_fonts_for_every_scale() {
    let mut project = project(json!([]));
    project
        .colors
        .insert("col_main_bg2".into(), "#102030".parse().unwrap());
    let colors = Compiler::new(&project).unwrap().theme().colors;
    assert!(colors.contains(&format!("col_main_bg2={}\n", 0x0030_2010)));
    // Имя папки картинок — латиницей: другое REAPER для Windows не найдёт.
    let folder = theme_io::image_folder("Проба");
    assert!(colors.contains(&format!("ui_img={folder}\n")), "{colors}");
    // Индикаторы рисует тема, и полосы REAPER поверх них не нужны.
    assert!(colors.contains("col_vudoint=0\n"));
    // Шрифты 1 и 2 в трёх масштабах — номера от нуля, по пять на масштаб.
    for slot in [0, 1, 5, 6, 10, 11] {
        assert!(
            colors.contains(&format!("user_font{slot}=")),
            "нет шрифта {slot}"
        );
    }
}

#[test]
fn a_project_with_problems_is_not_compiled() {
    let project = project(json!([{"id": "нет такого"}]));
    let problems = Compiler::new(&project).expect_err("ошибки проекта");
    assert_eq!(problems[0].fault, Fault::UnknownElement);
}

#[test]
fn window_background_is_marked_as_the_themes_own() {
    let mut project = Project::starter();
    let fill = "#102030".parse().unwrap();
    project.colors.insert("col_main_bg".into(), fill);
    let colors = Compiler::new(&project).unwrap().theme().colors;
    // Без старшего бита REAPER берёт вместо этого цвета цвет окон Windows.
    let expected = 0x8030_2010_u32 as i32;
    assert!(
        colors.contains(&format!("col_main_bg={expected}\n")),
        "{colors}"
    );
}

#[test]
fn color_under_a_picture_is_left_out() {
    // Цветом фона REAPER подкрасил бы картинку надписи.
    let mut project = project(json!([{
        "id": "label",
        "props": {"width": 80, "height": 20, "color": "text", "background": "accent"},
        "rules": [{"when": [{"flag": ["selected", true]}], "set": {"background": "solo", "color": "accent"}}],
    }]));
    let selected = |project: &Project| {
        let view = View::with(
            project,
            None,
            Scale::Normal,
            SIZE,
            &[("track_selected", 1.0)],
        );
        view.value("tcp.label.color").expect("цвет надписи")
    };
    let filled = selected(&project);
    assert_eq!(filled[7], 255.0, "без картинки фон закрашен");
    project
        .art
        .images
        .insert("tcp_namebg".into(), Default::default());
    let covered = selected(&project);
    assert_eq!(covered[..4], filled[..4], "цвет текста прежний");
    assert_eq!(covered[4..], [0.0; 4]);
}
