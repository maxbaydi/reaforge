//! Палитра и графика в файле проекта.

use catalog::Panel;
use project::{
    ButtonSkin, Custom, Element, Fault, File, Glyph, Icon, Paint, Palette, Picture, Project, Role,
    Shape, Skin, Style,
};
use theme_io::Color;

const SMALL: &str = r##"{
  "format": 1,
  "name": "Проба",
  "palette": {"accent": "#ff8800"},
  "colors": {"col_main_bg2": "panel", "col_cursor": "#ffffff"},
  "art": {
    "skins": [
      {"id": "Кнопка", "button": {"radius": 4, "face": "control"}},
      {"id": "Лампа", "button": {"radius": 10}},
      {"id": "Ручка", "knob": {"pointer": "accent"}}
    ],
    "images": {
      "track_mute_on": {"skin": "Лампа", "glyph": "text:M", "face": "mute"},
      "track_solo_off": {"glyph": "icon:solo", "ink": "text/80"},
      "track_fx_norm": {"file": {"normal": "fx.svg"}}
    },
    "files": {"fx.svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 8 8\"/>"}
  },
  "panels": {
    "track": {
      "props": {"width": 300, "height": 72},
      "elements": [
        {"id": "mute", "props": {"width": 20, "height": 20}},
        {"id": "custom.go", "custom": {"action": "40044"}, "props": {"width": 20, "height": 20}},
        {"id": "label", "props": {"width": 60, "color": "accent", "background": "panel/80"}}
      ]
    }
  }
}"##;

fn small() -> Project {
    Project::from_json(SMALL).expect("проба читается")
}

fn faults(change: impl FnOnce(&mut Project)) -> Vec<(String, Fault)> {
    let mut project = small();
    change(&mut project);
    let problems = project.problems().into_iter();
    problems
        .map(|problem| (problem.subject, problem.fault))
        .collect()
}

#[test]
fn palette_names_colors_and_fills_in_the_rest() {
    let project = small();
    let palette = &project.palette;
    assert_eq!(palette.color(Role::Accent), Color::new(0xff, 0x88, 0));
    // Незаданные цвета берутся из палитры по умолчанию.
    let default = Palette::default();
    assert_eq!(palette.color(Role::Mute), default.color(Role::Mute));
    let accent = "accent/80".parse::<Paint>().unwrap();
    assert_eq!(palette.rgba(accent), Some([0xff, 0x88, 0, 0x80]));
    assert_eq!(palette.rgba("track".parse().unwrap()), None);
}

#[test]
fn every_role_and_icon_has_its_own_name() {
    for role in Role::ALL {
        let paint = role.name().parse::<Paint>().unwrap();
        assert_eq!(paint.to_string(), role.name());
        assert_eq!(Role::from_name(role.name()), Some(role));
    }
    for icon in Icon::ALL {
        let glyph = Glyph::Icon(icon);
        assert_eq!(glyph.to_string().parse::<Glyph>().unwrap(), glyph);
    }
}

#[test]
fn skins_are_found_by_name_or_by_order() {
    let project = small();
    let radius = |image: &str| {
        let picture = project.art.images.get(image).cloned().unwrap_or_default();
        let skin: ButtonSkin = project.art.skin(picture.skin.as_deref());
        skin.radius
    };
    assert_eq!(radius("track_mute_on"), 10.0);
    // Без имени действует первый вид кнопки.
    assert_eq!(radius("track_solo_off"), 4.0);
    let without = Project::default();
    assert_eq!(without.art.skin::<ButtonSkin>(None), ButtonSkin::default());
}

#[test]
fn survives_a_round_trip() {
    let project = small();
    assert!(project.problems().is_empty(), "{:?}", project.problems());
    let text = project.to_json();
    assert_eq!(Project::from_json(&text).unwrap(), project);
    assert!(text.contains("\"icon:solo\""), "{text}");
    assert!(text.contains("\"panel/80\""), "{text}");
}

#[test]
fn a_clip_look_saved_before_lightening_reads_as_before() {
    let json = SMALL.replace(
        r#""skins": ["#,
        r#""skins": [{"id": "Клип", "item": {"radius": 6}},"#,
    );
    let project = Project::from_json(&json).unwrap();
    let Shape::Item(clip) = &project.art.skins[0].shape else {
        panic!("первый вид — клип");
    };
    assert_eq!(clip.radius, 6.0);
    assert_eq!(clip.selected_light, 0.0);
}

#[test]
fn a_button_look_saved_before_joints_is_round() {
    let json = SMALL.replace(
        r#""skins": ["#,
        r#""skins": [{"id": "Старая", "button": {"radius": 5}},"#,
    );
    let project = Project::from_json(&json).unwrap();
    let Shape::Button(button) = &project.art.skins[0].shape else {
        panic!("первый вид — кнопка");
    };
    assert_eq!(button.radius, 5.0);
    let flats = [
        button.flat_left,
        button.flat_right,
        button.flat_top,
        button.flat_bottom,
    ];
    assert_eq!(flats, [false; 4]);
}

#[test]
fn files_keep_vector_and_raster_pictures() {
    let svg = File::new(b"<svg/>".to_vec());
    assert_eq!(svg.svg(), Some("<svg/>"));
    let bytes = [0x89, b'P', b'N', b'G', 1, 2, 3].to_vec();
    let png = File::new(bytes.clone());
    assert_eq!((png.svg(), png.bytes()), (None, bytes.as_slice()));
    for file in [svg, png] {
        let text = serde_json::to_string(&file).unwrap();
        assert_eq!(serde_json::from_str::<File>(&text).unwrap(), file, "{text}");
    }
    assert!(serde_json::from_str::<File>("\"data:image/png;base64,###\"").is_err());
}

#[test]
fn explains_what_is_wrong_with_the_art() {
    let set = |name: &str, picture: Picture| {
        let name = name.to_owned();
        faults(move |project| {
            project.art.images.insert(name, picture);
        })
    };
    let skin = |name: &str| Picture {
        skin: Some(name.into()),
        ..Picture::default()
    };
    assert_eq!(
        set("no_such_image", Picture::default()),
        [("no_such_image".into(), Fault::UnknownImage)]
    );
    // Картинка своей кнопки называется по её имени.
    assert_eq!(set("tcp_custom_go", Picture::default()), []);
    assert_eq!(
        set("track_mute_off", skin("Нет")),
        [("track_mute_off".into(), Fault::UnknownSkin("Нет".into()))]
    );
    // Вид ручки кнопке не подходит.
    assert_eq!(
        set("track_mute_off", skin("Ручка")),
        [("track_mute_off".into(), Fault::UnknownSkin("Ручка".into()))]
    );
    let glyph = Picture {
        glyph: Some(Glyph::File("нет.svg".into())),
        ..Picture::default()
    };
    assert_eq!(
        set("track_mute_off", glyph),
        [(
            "track_mute_off".into(),
            Fault::UnknownFile("нет.svg".into())
        )]
    );
}

#[test]
fn track_color_is_only_for_panels() {
    let track = Paint::Track { alpha: 255 };
    let subject = faults(|project| {
        project.colors.insert("col_main_bg".into(), track);
    });
    assert_eq!(subject, [("col_main_bg".into(), Fault::TrackColor)]);
    let subject = faults(|project| {
        let skin = ButtonSkin {
            face: track,
            ..ButtonSkin::default()
        };
        project.art.skins.push(Skin {
            id: "Цвет".into(),
            shape: Shape::Button(skin),
        });
    });
    assert_eq!(subject, [("Цвет".into(), Fault::TrackColor)]);
    // А на панели цвет трека допустим.
    let design = |project: &mut Project| {
        let design = project.panels.get_mut(&Panel::Track).unwrap();
        let props = &mut design.elements[2].style.props;
        props.insert(catalog::Property::Color, project::Value::Paint(track));
    };
    assert_eq!(faults(design), []);
}

#[test]
fn own_element_cannot_be_named_like_a_property() {
    for name in ["custom.color", "custom.my.font", "custom.margin"] {
        let mut project = Project::starter();
        let design = project.panels.get_mut(&Panel::Track).unwrap();
        design.elements.push(Element {
            id: name.into(),
            custom: Some(Custom::default()),
            style: Style::default(),
        });
        let faults: Vec<Fault> = project.problems().into_iter().map(|p| p.fault).collect();
        assert_eq!(faults, [Fault::PropertyName], "{name}");
    }
}

#[test]
fn an_added_file_never_replaces_another() {
    let mut art = project::Art::default();
    let file = |text: &str| File::new(text.as_bytes().to_vec());
    assert_eq!(art.add_file("moon.svg", file("<a/>")), "moon.svg");
    assert_eq!(art.add_file("moon.svg", file("<a/>")), "moon.svg");
    assert_eq!(art.add_file("moon.svg", file("<b/>")), "moon 2.svg");
    assert_eq!(art.add_file("moon.svg", file("<c/>")), "moon 3.svg");
    assert_eq!(art.files.len(), 3);
}
