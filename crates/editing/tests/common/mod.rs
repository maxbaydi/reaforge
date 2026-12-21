//! Общая панель для проверок правки.

use catalog::Panel;
use editing::{Areas, View};
use preview::{Board, State};
use project::{Design, Project, Scale};
use serde_json::json;
use walter::Area;

pub fn project() -> Project {
    let text = json!({
        "format": 1, "name": "Проба",
        "fonts": [{"face": "Segoe UI", "size": 11}],
        "panels": {"track": {
            "layouts": ["Узкий"],
            "props": {"width": 300, "height": 72},
            "elements": [
                {"id": "mute", "props": {"x": 200, "y": 4, "width": 20, "height": 20, "anchor-left": 1, "anchor-right": 1},
                 "rules": [{"when": [{"height": ["<", 40]}], "set": {"x": 180}}]},
                {"id": "solo", "props": {"x": 224, "y": 10, "width": 20, "height": 20}},
                {"id": "fx", "props": {"x": 260, "y": 7, "width": 24, "height": 20}},
                {"id": "label", "props": {"width": 40, "height": 20, "grow": 1}},
                {"id": "recarm", "props": {"width": 20, "height": 20}},
                {"id": "volume", "props": {"width": 60, "height": 18}}
            ],
            "groups": [{"id": "Ряд", "flow": "row", "items": ["label", "recarm", "volume"],
                        "props": {"x": 0, "y": 40, "width": 180, "height": 20, "gap": 2}}]
        }}
    });
    Project::from_json(&text.to_string()).unwrap()
}

pub fn view(height: f32) -> View {
    View {
        width: 300.0,
        height,
        ..View::default()
    }
}

/// Места всех элементов и групп так, как их видит пользователь.
pub fn areas(project: &Project, view: &View) -> Areas {
    let board = Board::new(project, Panel::Track, view.layout.as_deref(), Scale::Normal);
    let mut state = State::new(view.width, view.height);
    state.flags.clone_from(&view.flags);
    let pieces = board.expect("проект без ошибок").arrange(&state);
    let places = pieces.into_iter().map(|piece| (piece.id, piece.area));
    Areas::new(&project.panels[&Panel::Track], places)
}

pub fn place(project: &Project, view: &View, id: &str) -> [f32; 4] {
    let Area {
        left,
        top,
        right,
        bottom,
    } = areas(project, view).get(id).expect("элемент виден");
    [left, top, right - left, bottom - top]
}

pub fn edit(project: &mut Project, change: impl FnOnce(&mut Design)) {
    change(project.panels.get_mut(&Panel::Track).unwrap());
}

pub fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}
