//! Цифры шкалы рядом с индикатором на холсте: там же, где их поставит REAPER.

use catalog::{Kind, Panel};
use preview::{Board, Piece, State};
use project::{Project, Scale};

/// Полоса микшера с индикатором высотой 204. `marks` — его свойства цифр в
/// записи файла темы.
fn project(marks: &str) -> Project {
    let document = format!(
        r#"{{
            "format": 1,
            "name": "Проба",
            "fonts": [{{"face": "Inter", "size": 11}}, {{"face": "Inter", "size": 8}}],
            "panels": {{"mixer": {{
                "props": {{"width": 84, "height": 400, "min-width": 40, "min-height": 100}},
                "elements": [
                    {{"id": "mute", "props": {{"x": 40, "y": 4, "width": 20, "height": 20}}}},
                    {{"id": "meter", "props": {{
                        "x": 20, "y": 100, "width": 12, "height": 204, "anchor-bottom": 1{marks}
                    }}}}
                ]
            }}}}
        }}"#
    );
    Project::from_json(&document).expect("проба читается")
}

fn pieces(project: &Project, scale: Scale, height: f32) -> Vec<Piece> {
    let board = Board::new(project, Panel::Mixer, None, scale).expect("проба без ошибок");
    board.arrange(&State::new(84.0, height))
}

fn meter(pieces: &[Piece]) -> &Piece {
    pieces
        .iter()
        .find(|piece| piece.id == "meter")
        .expect("индикатор")
}

fn texts(meter: &Piece) -> Vec<&str> {
    let captions = meter.marks.iter().map(|mark| mark.caption.as_deref());
    captions.map(|caption| caption.expect("цифра")).collect()
}

#[test]
fn the_meter_carries_its_numbers() {
    let project = project(r##", "marks": -1, "marks-width": 14, "font": 2, "color": "#c0c4c8""##);
    let pieces = pieces(&project, Scale::Normal, 400.0);
    let meter = meter(&pieces);
    assert_eq!(
        texts(meter),
        ["6", "0", "-6", "-12", "-24", "-36", "-48", "-60"]
    );
    let zero = &meter.marks[1];
    assert_eq!(zero.kind, Kind::Text);
    let area = (
        zero.area.left,
        zero.area.top,
        zero.area.right,
        zero.area.bottom,
    );
    assert_eq!(area, (4.0, 113.0, 18.0, 123.0));
    assert_eq!(zero.ink, Some([0xc0, 0xc4, 0xc8, 255]));
    assert_eq!(zero.text.font, Some(2));
    assert_eq!(zero.text.align, 1.0, "прижаты к индикатору");
    // Цифры — не элементы проекта: среди кусков панели их нет.
    assert!(pieces.iter().all(|piece| !piece.id.contains("rf_mark")));
}

#[test]
fn only_the_numbers_that_fit_are_shown() {
    let project = project(r#", "marks": 1, "marks-width": 14, "font": 2"#);
    let low = pieces(&project, Scale::Normal, 280.0);
    assert_eq!(texts(meter(&low)), ["0", "-12", "-24", "-36", "-48", "-60"]);
    let right = &meter(&low).marks[0];
    assert_eq!((right.area.left, right.area.right), (34.0, 48.0));
    assert_eq!(right.text.align, 0.0);
}

#[test]
fn numbers_grow_with_the_scale() {
    let project = project(r#", "marks": -1, "marks-width": 14, "font": 2"#);
    let large = pieces(&project, Scale::Large, 400.0);
    let zero = &meter(&large).marks[1];
    assert_eq!((zero.area.left, zero.area.right), (6.0, 27.0));
}

#[test]
fn a_plain_meter_has_none() {
    let project = project("");
    assert!(
        meter(&pieces(&project, Scale::Normal, 400.0))
            .marks
            .is_empty()
    );
}
