//! Справочник элементов: состав панелей, свойства, картинки и состояния.

use std::collections::HashSet;

use catalog::{
    Element, Flag, Format, Kind, Operator, Panel, Property, SCROLLBAR, Unit, Window, element,
    elements, frame, kind, name, window_images,
};

fn find(panel: Panel, id: &str) -> &'static Element {
    element(panel, id).unwrap_or_else(|| panic!("в справочнике нет {panel:?} {id}"))
}

/// Полное имя атрибута WALTER и место в списке координат.
fn target(panel: Panel, id: &str, property: Property) -> (String, usize) {
    let slot = find(panel, id)
        .kind
        .slot(property)
        .unwrap_or_else(|| panic!("{id}: нет свойства {property:?}"));
    (name(panel, id, slot.attribute), slot.index)
}

#[test]
fn every_panel_has_its_main_elements() {
    let expected: [(Panel, &[&str]); 6] = [
        (
            Panel::Track,
            &[
                "mute",
                "solo",
                "recarm",
                "volume",
                "label",
                "meter",
                "fxlist",
                "infoblock",
            ],
        ),
        (
            Panel::Mixer,
            &["mute", "volume", "meter", "extmixer.position", "fxlist"],
        ),
        (Panel::MasterTrack, &["mono", "volume.label", "sendlist"]),
        (Panel::MasterMixer, &["menubutton", "mono", "meter"]),
        (
            Panel::Envelope,
            &["arm", "bypass", "fader", "value", "mod", "learn", "hide"],
        ),
        (
            Panel::Transport,
            &[
                "play",
                "stop",
                "status",
                "bpm.edit",
                "rate.fader",
                "sel",
                "timebase",
            ],
        ),
    ];
    for (panel, ids) in expected {
        for id in ids {
            find(panel, id);
        }
    }
}

#[test]
fn elements_absent_from_a_panel_are_not_offered() {
    // У мастера нет записи, у микшера — отдельного места под список эффектов.
    assert!(element(Panel::MasterTrack, "recarm").is_none());
    assert!(element(Panel::MasterMixer, "folder").is_none());
    assert!(element(Panel::Mixer, "infoblock").is_none());
    assert!(!find(Panel::Mixer, "fxlist").kind.is_placed());
    assert!(find(Panel::Track, "fxlist").kind.is_placed());
}

#[test]
fn ids_are_unique_within_a_panel() {
    for panel in Panel::ALL {
        let mut known = HashSet::new();
        for element in elements(panel) {
            assert!(known.insert(element.id), "{panel:?}: повтор {}", element.id);
        }
    }
}

#[test]
fn attribute_names_match_walter() {
    use Property::*;
    let cases = [
        (Panel::Track, "mute", X, "tcp.mute", 0),
        (Panel::Track, "mute", AnchorBottom, "tcp.mute", 7),
        (
            Panel::Track,
            "volume.label",
            Background,
            "tcp.volume.label.color",
            4,
        ),
        (
            Panel::MasterMixer,
            "pan",
            Knob,
            "master.mcp.pan.fadermode",
            0,
        ),
        (
            Panel::Mixer,
            "meter",
            ScaleLitTopShadow,
            "mcp.meter.scale.color.lit.top",
            4,
        ),
        (Panel::Track, "fxlist", ColumnGap, "tcp.fxlist.margin", 7),
        (
            Panel::Transport,
            "rate.fader",
            ZeroLine,
            "trans.rate.fader.color",
            4,
        ),
        (Panel::Envelope, "value", Align, "envcp.value.margin", 4),
        (
            Panel::Mixer,
            "extmixer.position",
            Width,
            "mcp.extmixer.position",
            2,
        ),
    ];
    for (panel, id, property, name, index) in cases {
        assert_eq!(target(panel, id, property), (name.to_owned(), index));
    }
}

#[test]
fn frame_describes_the_panel_itself() {
    let slot = |panel, property| {
        let slot = frame(panel).kind.slot(property).expect("свойство панели");
        (name(panel, "", slot.attribute), slot.index)
    };
    assert_eq!(
        slot(Panel::Track, Property::MinWidth),
        ("tcp.size".into(), 2)
    );
    // У транспорта наименьший и наибольший размеры живут отдельно.
    assert_eq!(
        slot(Panel::Transport, Property::MinWidth),
        ("trans.size.minmax".into(), 0)
    );
    assert_eq!(
        slot(Panel::Transport, Property::DockedHeight),
        ("trans.size.dockedheight".into(), 0)
    );
    assert!(
        frame(Panel::Mixer)
            .kind
            .slot(Property::DockedHeight)
            .is_none()
    );
    assert!(!frame(Panel::Track).kind.is_placed());
}

#[test]
fn two_properties_never_share_a_slot() {
    for panel in Panel::ALL {
        for element in elements(panel).chain([frame(panel)]) {
            let mut taken = HashSet::new();
            for (property, slot) in element.kind.slots() {
                assert!(slot.index < 8);
                assert!(
                    taken.insert((slot.attribute, slot.index)),
                    "{panel:?} {}: {property:?} занимает чужое место",
                    element.id
                );
            }
        }
    }
}

#[test]
fn kinds_limit_the_properties() {
    let mute = find(Panel::Track, "mute").kind;
    assert_eq!(mute, Kind::Button);
    assert!(mute.accepts(Property::Visible) && mute.accepts(Property::Grow));
    assert!(!mute.accepts(Property::Font), "у кнопки нет шрифта");
    // Оформление списков микшера меняется, а места у них нет.
    let list = find(Panel::Mixer, "sendlist").kind;
    assert!(list.accepts(Property::RowHeight));
    assert!(!list.accepts(Property::X) && !list.accepts(Property::Visible));
}

#[test]
fn custom_elements_and_groups_have_their_own_kinds() {
    assert_eq!(kind(Panel::Transport, "custom.logo"), Some(Kind::Text));
    assert_eq!(kind(Panel::Transport, "play"), Some(Kind::Button));
    assert_eq!(kind(Panel::Transport, "mute"), None);
    assert!(Kind::Group.accepts(Property::Gap) && Kind::Group.accepts(Property::Align));
    assert!(!Kind::Text.accepts(Property::Gap) && !Kind::Group.accepts(Property::Color));
}

#[test]
fn units_say_what_scales_with_the_screen() {
    for (property, unit) in [
        (Property::Width, Unit::Pixels),
        (Property::MarginLeft, Unit::Pixels),
        (Property::AnchorLeft, Unit::Factor),
        (Property::Align, Unit::Factor),
        (Property::Background, Unit::Paint),
        (Property::Font, Unit::Font),
        (Property::Knob, Unit::Mode),
        (Property::Visible, Unit::Flag),
        (Property::Grow, Unit::Factor),
    ] {
        assert_eq!(property.unit(), unit, "{property:?}");
    }
}

#[test]
fn images_follow_the_panel() {
    let names = |panel, id| -> Vec<&str> {
        let images = find(panel, id).images;
        images.iter().map(|image| image.name).collect()
    };
    assert_eq!(
        names(Panel::Track, "mute"),
        ["track_mute_off", "track_mute_on"]
    );
    assert_eq!(names(Panel::Mixer, "mute"), ["mcp_mute_off", "mcp_mute_on"]);
    assert_eq!(names(Panel::MasterTrack, "io"), ["master_tcp_io"]);
    assert_eq!(names(Panel::MasterMixer, "menubutton"), ["mixer_menu"]);
    assert_eq!(
        names(Panel::Envelope, "bypass"),
        ["envcp_bypass_off", "envcp_bypass_on"]
    );
    for panel in Panel::ALL {
        for element in elements(panel).filter(|element| element.kind == Kind::Button) {
            assert!(
                !element.images.is_empty(),
                "{panel:?} {}: кнопка без картинки",
                element.id
            );
        }
    }
}

#[test]
fn flags_know_their_variables() {
    let selected = |panel| Flag::Selected.test(panel).map(|test| test.variable);
    assert_eq!(selected(Panel::Track), Some("track_selected"));
    assert_eq!(selected(Panel::Envelope), Some("env_selected"));
    assert_eq!(selected(Panel::Transport), None);

    let folder = Flag::Folder.test(Panel::Mixer).expect("папка в микшере");
    assert_eq!((folder.operator, folder.value), (Operator::Equal, 1.0));
    assert!(Flag::Folder.test(Panel::MasterMixer).is_none());
    assert!(Flag::Docked.test(Panel::Transport).is_some());

    // Значение, при котором состояние включено, должно проходить свою проверку.
    for panel in Panel::ALL {
        for test in Flag::ALL.iter().filter_map(|flag| flag.test(panel)) {
            assert!(test.operator.holds(test.enabled(), test.value), "{test:?}");
            assert!(!test.operator.holds(0.0, test.value), "{test:?}");
        }
    }
}

#[test]
fn names_in_files_are_stable() {
    let names = (Property::AnchorLeft, Panel::MasterTrack, Flag::Colored);
    assert_eq!(
        serde_json::to_string(&names).unwrap(),
        r#"["anchor-left","master-track","colored"]"#
    );
}

#[test]
fn every_picture_outside_the_panels_is_known_once() {
    let mut names: Vec<&str> = window_images().map(|known| known.name).collect();
    names.sort_unstable();
    let repeated = names.windows(2).find(|pair| pair[0] == pair[1]);
    assert_eq!(repeated, None);
    for window in Window::ALL {
        let mut own = window_images().filter(|known| known.window == window);
        assert!(own.next().is_some(), "{window:?}: картинок нет");
    }
}

#[test]
fn a_picture_may_repeat_only_a_known_one_of_the_same_kind() {
    let panels = Panel::ALL.into_iter().flat_map(|panel| {
        let elements = catalog::elements(panel);
        elements.flat_map(|element| {
            let images = element.images.iter();
            images.map(|image| (image.name, image.format(element.kind)))
        })
    });
    let mut known: Vec<_> = panels.collect();
    known.push((SCROLLBAR, Some(Format::Scrollbar)));
    let extras = window_images().filter(|image| image.is_extra);
    for (image, base) in extras.filter_map(|image| Some((image, image.base?))) {
        let found = known.iter().find(|(name, _)| *name == base);
        let format = found.and_then(|(_, format)| *format);
        assert_eq!(format, Some(image.format), "{}: {base}", image.name);
    }
}
