//! Раскладка предпросмотра: что видно, где стоит и чем закрашено.

use std::collections::BTreeMap;

use catalog::{Flag, Kind, Panel, Property};
use preview::{Board, Piece, State};
use project::{Project, Scale, Value};
use theme_io::Color;

fn board(panel: Panel) -> Board {
    Board::new(&Project::starter(), panel, None, Scale::Normal).expect("шаблон без ошибок")
}

fn ids(pieces: &[Piece]) -> Vec<&str> {
    pieces.iter().map(|piece| piece.id.as_str()).collect()
}

fn find<'a>(pieces: &'a [Piece], id: &str) -> &'a Piece {
    let piece = pieces.iter().find(|piece| piece.id == id);
    piece.unwrap_or_else(|| panic!("нет {id} среди {:?}", ids(pieces)))
}

#[test]
fn pieces_go_from_the_bottom_layer_up() {
    let pieces = board(Panel::Track).arrange(&State::new(320.0, 72.0));
    let order = ids(&pieces);
    assert_eq!(order[0], "custom.divider");
    let at = |id| order.iter().position(|known| *known == id).unwrap();
    assert!(at("custom.divider") < at("custom.stripe"));
    assert!(at("custom.stripe") < at("label"));
}

#[test]
fn hidden_elements_are_left_out() {
    let board = board(Panel::Track);
    let shown = |state: &State, id: &str| ids(&board.arrange(state)).contains(&id);
    let mut state = State::new(320.0, 96.0);
    assert!(!shown(&state, "recinput"));
    state.flags.insert(Flag::Armed);
    assert!(shown(&state, "recinput"));
    state.height = 48.0;
    assert!(!shown(&state, "recinput"), "не хватает высоты");
}

#[test]
fn track_color_and_parameters_change_the_look() {
    let board = board(Panel::Track);
    let mut state = State::new(320.0, 72.0);
    let plain = find(&board.arrange(&state), "custom.stripe").fill;
    state.flags.insert(Flag::Colored);
    state.track_color = Color::new(10, 200, 30);
    let pieces = board.arrange(&state);
    let colored = find(&pieces, "custom.stripe").fill;
    assert_ne!(plain, colored);
    assert_eq!(colored, Some([10, 200, 30, 255]));
    assert!(ids(&pieces).contains(&"custom.tint"));
    state.parameters.insert("track_colors".into(), 0);
    assert!(!ids(&board.arrange(&state)).contains(&"custom.tint"));
}

#[test]
fn flags_of_one_variable_add_up() {
    let board = board(Panel::Transport);
    let mut state = State::new(1000.0, 44.0);
    state.flags.extend([Flag::RateShown, Flag::SignatureShown]);
    let pieces = board.arrange(&state);
    find(&pieces, "rate.fader");
    find(&pieces, "curtimesig");
}

#[test]
fn knobs_and_faders_are_told_apart() {
    let pieces = board(Panel::Track).arrange(&State::new(320.0, 72.0));
    assert!(find(&pieces, "pan").is_knob);
    assert!(!find(&pieces, "volume").is_knob);
    assert_eq!(find(&pieces, "mute").kind, Kind::Button);
}

#[test]
fn text_has_its_font_and_alignment() {
    let pieces = board(Panel::Mixer).arrange(&State::new(84.0, 400.0));
    let label = &find(&pieces, "label").text;
    assert_eq!((label.font, label.align), (Some(2), 0.5));
    let pieces = board(Panel::Track).arrange(&State::new(320.0, 72.0));
    assert_eq!(find(&pieces, "label").text.margins[0], 4.0);
}

#[test]
fn layouts_and_scales_have_their_own_size() {
    let project = Project::starter();
    let size = |layout, scale| {
        let board = Board::new(&project, Panel::Mixer, layout, scale).unwrap();
        board.base_size(&State::new(84.0, 400.0))
    };
    assert_eq!(size(None, Scale::Normal), (84.0, 400.0));
    assert_eq!(size(Some("Узкий"), Scale::Normal), (56.0, 400.0));
    // Размер всегда в пикселях при 100 %.
    assert_eq!(size(Some("Узкий"), Scale::Large), (56.0, 400.0));

    let large = Board::new(&project, Panel::Track, None, Scale::Large).unwrap();
    let pieces = large.arrange(&State::new(320.0, 72.0));
    let divider = find(&pieces, "custom.divider").area;
    assert_eq!((divider.right, divider.bottom), (480.0, 108.0));
    assert_eq!(
        find(&pieces, "label").text.font,
        Some(2),
        "номер шрифта проекта"
    );
}

#[test]
fn a_broken_project_has_no_board() {
    let mut project = Project::starter();
    project.fonts.clear();
    assert!(Board::new(&project, Panel::Track, None, Scale::Normal).is_err());
}

/// Ширины и высоты панели, на которых проверяется шаблон. Ширину полосы
/// микшера задаёт макет, поэтому она не перебирается.
fn sizes(project: &Project, panel: Panel) -> Vec<(Option<f32>, f32)> {
    let grid = |widths: &[f32], heights: &[f32]| {
        let pairs = |height| widths.iter().map(move |width| (Some(*width), height));
        heights.iter().copied().flat_map(pairs).collect()
    };
    let steps = |from: u32, to: u32, step: usize| -> Vec<f32> {
        (from..=to).step_by(step).map(|size| size as f32).collect()
    };
    match panel {
        Panel::Track | Panel::MasterTrack => grid(&steps(120, 700, 37), &steps(24, 200, 6)),
        Panel::Envelope => grid(&steps(120, 700, 37), &steps(24, 120, 6)),
        Panel::Mixer | Panel::MasterMixer => {
            let heights = steps(160, 900, 20);
            heights.into_iter().map(|height| (None, height)).collect()
        }
        Panel::Transport => {
            let props = &project.panels[&panel].style.props;
            let Some(Value::Number(height)) = props.get(&Property::Height) else {
                panic!("у транспорта нет высоты");
            };
            grid(&steps(420, 1900, 40), &[*height])
        }
    }
}

/// Готовая тема при любых размерах: ничего не наезжает и не выходит за панель.
fn never_overlaps(project: &Project) {
    let busy = [
        Flag::Armed,
        Flag::WidePan,
        Flag::EffectEnvelope,
        Flag::RateShown,
        Flag::SignatureShown,
    ];
    // Накладка → первый размер, при котором она случилась.
    let mut clashes = BTreeMap::new();
    for panel in Panel::ALL {
        let named = project.panels[&panel].layouts.iter();
        let layouts = std::iter::once(None).chain(named.map(|name| Some(name.as_str())));
        for (layout, scale) in layouts.flat_map(|layout| Scale::ALL.map(|scale| (layout, scale))) {
            let board = Board::new(project, panel, layout, scale).unwrap();
            for (width, height) in sizes(project, panel) {
                let mut state = State::new(width.unwrap_or(0.0), height);
                state.width = width.unwrap_or_else(|| board.base_size(&state).0);
                for flags in [&[][..], &busy[..]] {
                    state.flags = flags.iter().copied().collect();
                    if let Some(text) = clash(&board.arrange(&state), &state, scale) {
                        let place = format!("{panel:?} {layout:?} {scale:?}: {text}");
                        clashes.entry(place).or_insert((state.width, height));
                    }
                }
            }
        }
    }
    assert!(clashes.is_empty(), "{clashes:#?}");
}

#[test]
fn the_starter_never_overlaps() {
    never_overlaps(&Project::starter());
}

#[test]
fn the_showcase_never_overlaps() {
    never_overlaps(&library::showcase());
}

#[test]
fn the_studio_theme_never_overlaps() {
    never_overlaps(&library::studio());
}

#[test]
fn the_cube_theme_never_overlaps() {
    never_overlaps(&library::cube());
}

/// Первая накладка среди элементов, которые не служат фоном.
fn clash(pieces: &[Piece], state: &State, scale: Scale) -> Option<String> {
    let (width, height) = (state.width * scale.factor(), state.height * scale.factor());
    let front: Vec<&Piece> = pieces
        .iter()
        .filter(|piece| !piece.id.starts_with("custom."))
        .collect();
    for (index, piece) in front.iter().enumerate() {
        let a = piece.area;
        if a.left < 0.0 || a.top < 0.0 || a.right > width || a.bottom > height {
            return Some(format!("{} вне панели", piece.id));
        }
        for other in &front[index + 1..] {
            let b = other.area;
            if a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom {
                return Some(format!("{} и {}", piece.id, other.id));
            }
        }
    }
    None
}
