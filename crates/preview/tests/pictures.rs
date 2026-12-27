//! Картинки на холсте: та же подкраска, что в REAPER.

use catalog::{Flag, Panel};
use preview::{Board, Dye, Piece, State};
use project::{Project, Scale};
use theme_io::Color;

fn piece(props: &str, colored: bool) -> Piece {
    let document = format!(
        r##"{{
            "format": 1,
            "name": "Проба",
            "panels": {{"mixer": {{
                "props": {{"width": 84, "height": 400, "min-width": 40, "min-height": 100}},
                "elements": [{{
                    "id": "custom.wood",
                    "custom": {{"picture": true}},
                    "props": {{"x": 4, "y": 4, "width": 60, "height": 20{props}}}
                }}]
            }}}}
        }}"##
    );
    let project = Project::from_json(&document).expect("проба читается");
    let board = Board::new(&project, Panel::Mixer, None, Scale::Normal).expect("без ошибок");
    let mut state = State::new(84.0, 400.0);
    if colored {
        state.flags.insert(Flag::Colored);
        state.track_color = Color::new(200, 40, 90);
    }
    board.arrange(&state).remove(0)
}

#[test]
fn a_picture_is_shown_by_its_image() {
    let piece = piece("", false);
    assert_eq!(piece.image.as_deref(), Some("mcp_custom_wood"));
    assert_eq!((piece.fill, piece.dye), (None, None));
}

#[test]
fn its_background_is_a_dye() {
    let own = piece(r##", "background": "#3c3cc880""##, false);
    assert_eq!((own.fill, own.dye), (None, Some([60, 60, 200, 128])));
    let track = piece(r#", "background": "track""#, true);
    assert_eq!(track.dye, Some([200, 40, 90, 255]));
}

/// Точки, снятые с REAPER 7.84: цвет подкраски, прежний цвет и новый.
const TAKEN: [([u8; 4], [u8; 3], [u8; 3]); 18] = [
    ([0, 180, 0, 255], [64, 64, 64], [7, 126, 7]),
    ([0, 180, 0, 255], [128, 128, 128], [39, 254, 39]),
    ([0, 180, 0, 255], [255, 255, 255], [103, 255, 103]),
    ([0, 180, 0, 255], [200, 100, 50], [75, 198, 0]),
    // Под прозрачной точкой — сама панель: подкрашена и она.
    ([0, 180, 0, 255], [121, 43, 136], [36, 84, 43]),
    ([255, 200, 0, 255], [0, 0, 0], [19, 12, 0]),
    ([255, 200, 0, 255], [64, 64, 64], [104, 86, 19]),
    ([255, 200, 0, 255], [192, 192, 192], [255, 234, 83]),
    ([60, 60, 200, 255], [64, 64, 64], [38, 38, 98]),
    ([60, 60, 200, 255], [128, 128, 128], [88, 88, 190]),
    ([60, 60, 200, 255], [50, 100, 200], [27, 67, 255]),
    ([20, 20, 20, 255], [128, 128, 128], [101, 101, 101]),
    ([20, 20, 20, 255], [255, 255, 255], [228, 228, 228]),
    ([240, 240, 240, 255], [0, 0, 0], [28, 28, 28]),
    ([240, 240, 240, 255], [128, 128, 128], [156, 156, 156]),
    // Полупрозрачная подкраска смешивается с прежним цветом.
    ([60, 60, 200, 128], [128, 128, 128], [107, 107, 159]),
    ([60, 60, 200, 128], [64, 64, 64], [51, 51, 81]),
    ([60, 60, 200, 128], [200, 100, 50], [171, 83, 64]),
];

#[test]
fn the_dye_works_as_in_reaper() {
    const TOLERANCE: i32 = 2;
    for (color, before, after) in TAKEN {
        let got = Dye::new(color).apply(before);
        for (got, after) in got.into_iter().zip(after) {
            let away = (i32::from(got) - i32::from(after)).abs();
            assert!(
                away <= TOLERANCE,
                "{color:?} на {before:?}: {got}, а в REAPER {after}"
            );
        }
    }
}
