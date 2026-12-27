//! Картинки, без которых REAPER обходится: клавиши, вкладки, фоны, окно маршрутов.

use std::collections::BTreeMap;

use art::{Plan, Sprite};
use catalog::{Format, Window, WindowImage, window_images};
use image::RgbaImage;
use project::{
    Drawing, Fault, File, Paint, Picture, PlateSkin, Project, Role, Scale, ScrollSkin, Shape, Skin,
    color_key,
};
use theme_io::Color;

const PINK: [u8; 4] = [255, 0, 255, 255];
fn red() -> Paint {
    Paint::solid(Color { r: 200, g: 0, b: 0 })
}
/// Рисунок с рамкой: видно, что край не растянут.
const FRAMED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 20"><path fill="#00a03c" d="M0 0h40v20H0z"/><path fill="none" stroke="#fff" d="M.5.5h39v19H.5z"/></svg>"##;

fn files(project: &Project) -> BTreeMap<String, RgbaImage> {
    let files = Plan::new(project).files().expect("картинки рисуются");
    let decode = |bytes: Vec<u8>| image::load_from_memory(&bytes).unwrap().into_rgba8();
    files
        .into_iter()
        .map(|(path, png)| (path, decode(png)))
        .collect()
}

fn sprite(project: &Project, image: &str) -> Sprite {
    let plan = Plan::new(project);
    let mut slots = plan.slots().iter();
    let slot = slots.find(|slot| slot.image == image).expect("место есть");
    plan.sprite(slot, Scale::Normal).expect("картинка рисуется")
}

fn extras() -> impl Iterator<Item = WindowImage> {
    window_images().filter(|known| known.is_extra)
}

/// Тема, где эта картинка нарисована файлом.
fn drawn(image: &str, edge: f32) -> Project {
    let mut project = Project::starter();
    let file = File::new(FRAMED.as_bytes().to_vec());
    let picture = Picture {
        file: Some(Drawing {
            normal: project.art.add_file("framed.svg", file),
            edge,
            ..Drawing::default()
        }),
        ..Picture::default()
    };
    project.art.images.insert(image.to_owned(), picture);
    assert_eq!(project.problems(), []);
    project
}

/// Тема, где эти картинки нарисованы плоской красной пластиной.
fn plated(images: &[&str], inset: f32) -> Project {
    let mut project = Project::starter();
    let shape = Shape::Plate(PlateSkin {
        face: red(),
        inset,
        relief: 0.0,
        ..PlateSkin::default()
    });
    let id = "Плашка".to_owned();
    project.art.skins.push(Skin { id, shape });
    for image in images {
        let picture = project.art.images.entry((*image).to_owned()).or_default();
        picture.skin = Some("Плашка".into());
    }
    assert_eq!(project.problems(), []);
    project
}

#[test]
fn nothing_extra_gets_into_a_theme_by_itself() {
    let project = Project::starter();
    let files = files(&project);
    let plan = Plan::new(&project);
    for known in extras() {
        let name = known.name;
        assert!(!files.contains_key(&format!("{name}.png")), "{name}");
        let slot = plan.slots().iter().find(|slot| slot.image == name);
        assert!(slot.is_some_and(art::Slot::is_spare), "{name}: места нет");
    }
}

#[test]
fn only_the_changed_picture_is_written() {
    let project = drawn("transport_group_bg", 0.0);
    let files = files(&project);
    let size = |path: &str| files[path].dimensions();
    let (width, height) = size("transport_group_bg.png");
    assert_eq!(size("200/transport_group_bg.png"), (width * 2, height * 2));
    assert!(files.contains_key("150/transport_group_bg.png"));
    assert_eq!(files["transport_group_bg.png"].get_pixel(8, 8).0[1], 160);
    for name in ["piano_black_key", "tab_down", "toolbar_bg"] {
        assert!(!files.contains_key(&format!("{name}.png")), "{name}");
    }
}

/// Проверено в REAPER 7.84: одну клавишу или одну вкладку он не берёт.
#[test]
fn keys_and_tabs_come_in_sets() {
    let project = drawn("piano_black_key", 0.0);
    let keys = files(&project);
    let color = |key: &str| {
        let key = color_key(key).expect("ключ есть");
        let color = project.window_color(key).expect("цвет есть");
        [color.r, color.g, color.b, 255]
    };
    let white = &keys["piano_white_key.png"];
    let (width, height) = white.dimensions();
    // Остальные клавиши выглядят так же, как без картинок: цветом и чертой между
    // белыми.
    let (inside, last) = (white.get_pixel(1, 1).0, height - 2);
    assert_eq!(inside, color("midi_pkey1"));
    assert_eq!(white.get_pixel(width / 2, last).0, color("midi_pkey3"));
    for name in ["piano_white_key_sel", "piano_black_key_sel"] {
        assert!(keys.contains_key(&format!("{name}.png")), "{name}");
    }
    assert!(!keys.contains_key("tab_down.png"));
    let tabs = files(&drawn("tab_down", 0.0));
    assert!(tabs.contains_key("tab_down_sel.png"));
    assert!(
        !tabs.contains_key("tab_up.png"),
        "верхние вкладки — другой набор"
    );
}

/// Проверено там же: прозрачное место тулбара REAPER красит как попало, а у вкладки
/// без полупрозрачных точек — чёрным.
#[test]
fn nothing_shines_through_a_toolbar_or_a_tab() {
    let places = [
        ("toolbar_bg", "col_main_bg2"),
        ("tab_down", "docker_bg"),
        ("piano_white_key", "midi_pkey1"),
    ];
    let project = plated(&places.map(|(name, _)| name), 4.0);
    for (name, under) in places {
        let image = sprite(&project, name).image;
        assert!(image.pixels().all(|pixel| pixel[3] == 255), "{name}");
        let color = color_key(under).and_then(|key| project.window_color(key));
        let color = color.expect("цвет есть");
        assert_eq!(
            image.get_pixel(1, 1).0,
            [color.r, color.g, color.b, 255],
            "{name}"
        );
    }
}

#[test]
fn a_background_keeps_its_edges() {
    let files = files(&drawn("tab_down_sel", 6.0));
    let image = &files["tab_down_sel.png"];
    // Розовые линии в углах отмечают шесть пикселей, которые не растягиваются.
    let marks = |y: u32| {
        let row = (0..image.width()).filter(|x| image.get_pixel(*x, y).0 == PINK);
        row.count()
    };
    assert_eq!((marks(0), marks(image.height() - 1)), (7, 7));
}

#[test]
fn a_selected_key_differs_when_a_plate_is_chosen() {
    let mut project = Project::starter();
    let shape = Shape::Plate(PlateSkin {
        face: red(),
        relief: 0.0,
        ..PlateSkin::default()
    });
    let id = "Клавиши".to_owned();
    project.art.skins.push(Skin {
        id: id.clone(),
        shape,
    });
    for name in ["piano_white_key", "piano_white_key_sel"] {
        let picture = project.art.images.entry(name.into()).or_default();
        picture.skin = Some(id.clone());
    }
    assert_eq!(project.problems(), []);
    let middle = |name: &str| {
        let sprite = sprite(&project, name);
        let (width, height) = sprite.image.dimensions();
        *sprite.image.get_pixel(width / 2, height / 2)
    };
    assert_eq!(middle("piano_white_key").0, [200, 0, 0, 255]);
    let selected = project.palette.color(Role::Selected);
    let color = middle("piano_white_key_sel").0;
    assert_eq!(color[..3], [selected.r, selected.g, selected.b]);
}

#[test]
fn an_unchanged_button_repeats_the_track_panel() {
    let mut project = Project::starter();
    let before = sprite(&project, "gen_mute_off");
    let picture = project.art.images.entry("track_mute_off".into());
    picture.or_default().face = Some(red());
    let after = sprite(&project, "gen_mute_off");
    assert!(before.image != after.image, "REAPER взял бы кнопку панели");
    assert!(!files(&project).contains_key("gen_mute_off.png"));
}

#[test]
fn a_look_of_the_window_dresses_its_buttons_only() {
    let mut project = Project::starter();
    let look = "Без рамки".to_owned();
    project.art.windows.insert(Window::Routing, look);
    assert_eq!(project.problems(), []);
    let files = files(&project);
    for known in extras().filter(|known| known.window == Window::Routing) {
        let is_written = files.contains_key(&format!("{}.png", known.name));
        assert_eq!(is_written, known.format == Format::Button, "{}", known.name);
    }
}

#[test]
fn the_fader_of_the_routing_window_keeps_its_fill() {
    let mut project = Project::starter();
    let Some(Shape::Fader(skin)) = project
        .art
        .skins
        .iter_mut()
        .map(|skin| &mut skin.shape)
        .find(|shape| matches!(shape, Shape::Fader(_)))
    else {
        panic!("в теме нет вида фейдера")
    };
    skin.filled = true;
    let picture = project.art.images.entry("gen_volthumb_horz".into());
    picture.or_default().face = Some(red());
    let thumb = sprite(&project, "gen_volthumb_horz");
    assert!(thumb.margins.left >= art::FILL_REACH, "заливки нет");
}

#[test]
fn a_scrollbar_of_one_window_follows_the_common_one() {
    let mut project = Project::starter();
    let common = sprite(&project, "scrollbar");
    assert!(sprite(&project, "scrollbar_2").image == common.image);
    let bar = |thumb: Paint| {
        Shape::Scroll(ScrollSkin {
            thumb,
            ..ScrollSkin::default()
        })
    };
    for (id, shape) in [
        ("Общая", Shape::Scroll(ScrollSkin::default())),
        ("Своя", bar(red())),
    ] {
        let id = id.to_owned();
        project.art.skins.push(Skin { id, shape });
    }
    assert!(sprite(&project, "scrollbar").image == common.image);
    let picture = project.art.images.entry("scrollbar_3".into());
    picture.or_default().skin = Some("Своя".into());
    assert_eq!(project.problems(), []);
    let files = files(&project);
    assert_eq!(files["scrollbar_3.png"].dimensions(), (204, 238));
    assert!(files["scrollbar_3.png"] != files["scrollbar.png"]);
    assert!(!files.contains_key("200/scrollbar_3.png"));
    assert!(!files.contains_key("scrollbar_2.png"));
}

#[test]
fn a_scrollbar_has_a_shape_of_its_own() {
    let mut project = Project::starter();
    let shape = Shape::Scroll(ScrollSkin {
        track: Paint::role(Role::Field),
        thumb: red(),
        inset: 6.0,
        radius: 0.0,
        arrows: false,
        ..ScrollSkin::default()
    });
    let id = "Прокрутка".to_owned();
    project.art.skins.push(Skin { id, shape });
    assert_eq!(project.problems(), []);
    let image = sprite(&project, "scrollbar").image;
    let field = project.palette.color(Role::Field);
    let is_field = |x: u32, y: u32| image.get_pixel(x, y).0[..3] == [field.r, field.g, field.b];
    // Ползунок стоит в 6 пикселях от края полосы, углы у него прямые.
    assert!(is_field(80, 42) && is_field(80, 48));
    assert_eq!(image.get_pixel(80, 45).0, [200, 0, 0, 255]);
    assert_eq!(image.get_pixel(2, 43).0, [200, 0, 0, 255]);
    // Знаков на кнопках нет.
    let button = (116..133).flat_map(|x| (121..138).map(move |y| (x, y)));
    assert!(button.into_iter().all(|(x, y)| is_field(x, y)));
}

#[test]
fn a_foreign_look_is_a_problem() {
    let mut project = Project::starter();
    let picture = project.art.images.entry("toolbar_bg".into());
    picture.or_default().skin = Some("Без рамки".into());
    let problems = project.problems();
    assert_eq!(problems[0].fault, Fault::UnknownSkin("Без рамки".into()));
}

/// Проверено в REAPER 7.84: метку он ставит как есть, вместе с розовыми линиями.
#[test]
fn marks_are_written_in_their_own_size_without_guides() {
    let mut project = plated(&["item_seldot"], 1.0);
    for (name, picture) in [
        ("tcp_infoblock_mute", drawn("tcp_infoblock_mute", 3.0)),
        ("meter_mute", drawn("meter_mute", 0.0)),
    ] {
        project.art.files.extend(picture.art.files);
        project.art.images.extend(picture.art.images);
        assert!(project.art.images.contains_key(name));
    }
    let flat = project.art.images.entry("meter_unsolo".into());
    flat.or_default().face = Some(red());
    let files = files(&project);
    for (name, width, height) in [
        ("item_seldot", 9.0, 9.0),
        ("tcp_infoblock_mute", 60.0, 20.0),
        ("meter_mute", 12.0, 12.0),
        ("meter_unsolo", 12.0, 12.0),
    ] {
        for (folder, scale) in [("", 1.0), ("150/", 1.5), ("200/", 2.0_f32)] {
            let path = format!("{folder}{name}.png");
            let size = |side: f32| (side * scale).round() as u32;
            let image = &files[&path];
            assert_eq!(image.dimensions(), (size(width), size(height)), "{path}");
            assert!(image.pixels().all(|pixel| pixel.0 != PINK), "{path}");
        }
    }
}

/// Выделенную вкладку и клавишу правят отдельно от обычной: цвет вида — её цвет.
#[test]
fn a_selected_picture_takes_the_color_of_its_own_look() {
    let names = ["tab_down_sel", "tab_up_sel", "piano_white_key_sel"];
    let project = plated(&names, 0.0);
    for name in names {
        let image = sprite(&project, name).image;
        let (width, height) = image.dimensions();
        let middle = image.get_pixel(width / 2, height / 2).0;
        assert_eq!(middle, [200, 0, 0, 255], "{name}");
    }
}
