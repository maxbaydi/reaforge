//! Все панели сразу: что пересобирается и перерисовывается после правки.

use std::rc::Rc;

use art::Plan;
use catalog::{Flag, Panel, Property};
use preview::{Board, Boards, Gallery, State};
use project::{Project, Scale, Shape, Value};

fn renew(old: &Boards, project: &Project) -> Boards {
    let boards = old.renew(project, &Panel::ALL, |_| None, Scale::Normal);
    boards.expect("шаблон без ошибок")
}

fn same(old: &Boards, new: &Boards, panel: Panel) -> bool {
    Rc::ptr_eq(old.get(panel).unwrap(), new.get(panel).unwrap())
}

#[test]
fn every_panel_is_built_like_a_single_one() {
    let project = Project::starter();
    let boards = renew(&Boards::default(), &project);
    let state = State::new(320.0, 96.0);
    for panel in Panel::ALL {
        let single = Board::new(&project, panel, None, Scale::Normal).unwrap();
        assert_eq!(
            boards.get(panel).unwrap().arrange(&state),
            single.arrange(&state)
        );
    }
}

#[test]
fn an_edit_rebuilds_only_its_panel() {
    let mut project = Project::starter();
    let old = renew(&Boards::default(), &project);
    assert_eq!(old, renew(&old, &project), "ничего не изменилось");
    let design = project.panels.get_mut(&Panel::Mixer).unwrap();
    let mute = design
        .elements
        .iter_mut()
        .find(|element| element.id == "mute");
    let props = &mut mute.unwrap().style.props;
    props.insert(Property::Width, Value::Number(33.0));
    let new = renew(&old, &project);
    assert_ne!(old, new);
    for panel in Panel::ALL {
        assert_eq!(same(&old, &new, panel), panel != Panel::Mixer, "{panel:?}");
    }
}

#[test]
fn a_new_caption_is_noticed_too() {
    // Текста своего элемента в раскладке панели нет, но на холсте он виден.
    let mut project = Project::starter();
    let old = renew(&Boards::default(), &project);
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let custom = design
        .elements
        .iter_mut()
        .find_map(|element| element.custom.as_mut());
    custom.unwrap().text = "Другая надпись".into();
    assert!(!same(&old, &renew(&old, &project), Panel::Track));
}

#[test]
fn a_broken_project_names_its_problems() {
    let mut project = Project::starter();
    project.fonts.clear();
    let result = Boards::default().renew(&project, &Panel::ALL, |_| None, Scale::Normal);
    assert!(!result.unwrap_err().is_empty());
}

#[test]
fn only_changed_pictures_get_new_styles() {
    let mut project = Project::starter();
    let old = Gallery::new(&Plan::new(&project), Scale::Normal).unwrap();
    for skin in &mut project.art.skins {
        if let Shape::Fader(fader) = &mut skin.shape {
            fader.radius += 2.0;
        }
    }
    let new = Gallery::new(&Plan::new(&project), Scale::Normal).unwrap();
    let pairs = old.styles().iter().zip(new.styles());
    let slots = old.slots().iter();
    let changed: Vec<&str> = pairs
        .zip(slots)
        .filter(|((old, new), _)| old != new)
        .map(|(_, slot)| slot.element.as_str())
        .collect();
    assert_eq!(old.styles().len(), old.slots().len());
    assert!(changed.contains(&"volume"), "{changed:?}");
    assert!(!changed.contains(&"mute"), "{changed:?}");
}

#[test]
fn pictures_of_a_part_are_known_by_name() {
    let project = Project::starter();
    let of = |panel| art::images(&project, panel);
    let (track, mixer) = (of(Some(Panel::Track)), of(Some(Panel::Mixer)));
    assert!(track.contains("track_mute_off") && !track.contains("mcp_mute_off"));
    assert!(mixer.contains("mcp_mute_off") && !mixer.contains("track_mute_off"));
    assert!(of(None).contains("toolbar_save") && of(None).contains("item_bg"));
    let plan = Plan::for_panel(&project, Panel::Track);
    let names = plan.slots().iter().map(|slot| slot.image.clone());
    assert_eq!(names.collect::<std::collections::BTreeSet<_>>(), track);
}

#[test]
fn single_buttons_can_be_lit() {
    let project = Project::starter();
    let board = Board::new(&project, Panel::Track, None, Scale::Normal).unwrap();
    let mut state = State::new(320.0, 72.0);
    state.on = &["solo"];
    state.flags.insert(Flag::Selected);
    let image = |id: &str| {
        let pieces = board.arrange(&state).into_iter();
        let mut pieces = pieces.filter(|piece| piece.id == id);
        pieces.next().and_then(|piece| piece.image).unwrap()
    };
    assert_eq!(image("solo"), "track_solo_on");
    assert_eq!(image("mute"), "track_mute_off");
}
