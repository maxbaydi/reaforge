//! Стартовый шаблон: с него начинается каждая новая тема.

use catalog::Panel;
use project::Project;

#[test]
fn covers_every_panel_without_problems() {
    let starter = Project::starter();
    let problems: Vec<String> = starter.problems().iter().map(ToString::to_string).collect();
    assert!(problems.is_empty(), "{problems:#?}");
    for panel in Panel::ALL {
        let design = &starter.panels[&panel];
        let size = &design.style.props;
        assert!(size.contains_key(&catalog::Property::Width), "{panel:?}");
        assert!(design.elements.len() >= 8, "{panel:?}");
    }
}

#[test]
fn has_what_a_track_cannot_live_without() {
    let starter = Project::starter();
    for (panel, ids) in [
        (
            Panel::Track,
            ["label", "mute", "solo", "recarm", "volume", "pan", "meter"].as_slice(),
        ),
        (
            Panel::Mixer,
            &["label", "mute", "solo", "recarm", "volume", "pan", "meter"],
        ),
        (Panel::MasterMixer, &["volume", "meter", "mute"]),
        (
            Panel::Transport,
            &["play", "stop", "rec", "status", "bpm.edit"],
        ),
        (Panel::Envelope, &["label", "fader", "bypass", "hide"]),
    ] {
        let elements = &starter.panels[&panel].elements;
        for id in ids {
            assert!(
                elements.iter().any(|element| element.id == *id),
                "{panel:?} {id}"
            );
        }
    }
}
