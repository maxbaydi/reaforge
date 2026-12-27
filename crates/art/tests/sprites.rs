//! Картинки темы: размеры, число кадров, служебные линии и цвета.
//!
//! Готовые файлы разбираются тем же способом, каким их читает REAPER.

use std::collections::BTreeMap;

use art::{KNOB_FRAMES, Plan};
use catalog::{Axis, Flag, Format, Panel, Property};
use image::{Rgba, RgbaImage};
use project::{
    Condition, Drawing, FaderSkin, File, Glyph, Paint, Picture, Project, Props, Role, Rule, Scale,
    Shape, Skin, Value,
};
use theme_io::{Color, KnobStack, Sliced};

const PINK: [u8; 3] = [255, 0, 255];

fn files(project: &Project) -> BTreeMap<String, RgbaImage> {
    let files = Plan::new(project).files().expect("картинки рисуются");
    let decode = |bytes: Vec<u8>| image::load_from_memory(&bytes).unwrap().into_rgba8();
    files
        .into_iter()
        .map(|(path, png)| (path, decode(png)))
        .collect()
}

fn path(name: &str, scale: Scale) -> String {
    match scale {
        Scale::Normal => format!("{name}.png"),
        _ => format!("{}/{name}.png", scale.percent()),
    }
}

/// Шаблон, у которого меняется одна картинка.
fn starter_with(name: &str, picture: Picture) -> Project {
    let mut project = Project::starter();
    project.art.images.insert(name.into(), picture);
    project
}

fn rgb(pixel: &Rgba<u8>) -> [u8; 3] {
    [pixel[0], pixel[1], pixel[2]]
}

/// Насколько цвета различаются: сумма по каналам.
fn distance(a: [u8; 3], color: Color) -> u32 {
    let b = [color.r, color.g, color.b];
    a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b))).sum()
}

fn brightness(image: &RgbaImage) -> u32 {
    let sum = |pixel: &Rgba<u8>| {
        let [r, g, b, a] = pixel.0.map(u32::from);
        (r + g + b) * a / 255
    };
    image.pixels().map(sum).sum::<u32>() / (image.width() * image.height())
}

#[test]
fn every_picture_has_the_shape_reaper_expects() {
    let project = Project::starter();
    let files = files(&project);
    // Картинки вне панелей проверяет `windows.rs`.
    let plans = Panel::ALL.map(|panel| Plan::for_panel(&project, panel));
    let slots = plans.iter().flat_map(Plan::slots);
    let slots: Vec<_> = slots.filter(|slot| !slot.is_spare()).collect();
    assert!(slots.len() > 100, "{}", slots.len());
    for slot in slots {
        for scale in Scale::ALL {
            let name = path(&slot.image, scale);
            let image = files.get(&name).unwrap_or_else(|| panic!("нет {name}"));
            let size = |length: f32| (length * scale.factor()).round() as u32;
            let (width, height) = (size(slot.width), size(slot.height));
            let sliced = Sliced::new(image.clone());
            let (inner, margins) = (sliced.image.dimensions(), sliced.margins);
            match slot.format {
                Format::Button => assert_eq!(image.dimensions(), (width * 3, height), "{name}"),
                Format::Knob => {
                    let stack = KnobStack::new(image);
                    let side = width.min(height);
                    assert_eq!(stack.len(), KNOB_FRAMES, "{name}");
                    assert_eq!(stack.frame_size(), (side, side), "{name}");
                }
                Format::Row => assert_eq!(inner.1, height * 3, "{name}"),
                Format::Groove(Axis::Horizontal) => {
                    assert_eq!(inner.1, height, "{name}");
                    assert!(margins.left + margins.right < inner.0, "{name}");
                }
                Format::Groove(Axis::Vertical) => {
                    assert_eq!(inner.0, width, "{name}");
                    assert!(margins.top + margins.bottom < inner.1, "{name}");
                }
                // Выступы одинаковы, поэтому движок остаётся посередине.
                Format::Thumb(Axis::Horizontal) => {
                    assert_eq!(margins.left, margins.right);
                    // Последнюю строку REAPER отбрасывает: она служебная.
                    let last = image.height() - 1;
                    let hidden =
                        |x| matches!(image.get_pixel(x, last).0, [_, _, _, 0] | [255, 0, 255, _]);
                    assert!((0..image.width()).all(hidden), "{name}");
                }
                Format::Thumb(Axis::Vertical) => assert_eq!(margins.top, margins.bottom),
                Format::Strip(Axis::Vertical) => assert_eq!(image.width() % 8, 0, "{name}"),
                Format::Strip(Axis::Horizontal) => assert_eq!(image.height() % 8, 0, "{name}"),
                Format::Clip(Axis::Vertical) => assert_eq!(image.height() % 2, 0, "{name}"),
                Format::Clip(Axis::Horizontal) => assert_eq!(image.width() % 2, 0, "{name}"),
                // Клипы проверяет `items.rs`.
                Format::Backdrop
                | Format::Item
                | Format::Well
                | Format::Overlay
                | Format::Scrollbar => {}
            }
        }
    }
}

#[test]
fn only_pictures_of_used_elements_are_drawn() {
    let mut project = Project::starter();
    for design in project.panels.values_mut() {
        design.elements.retain(|element| element.id != "phase");
    }
    let files = files(&project);
    assert!(!files.contains_key("track_phase_norm.png"));
    assert!(files.contains_key("track_mute_on.png"));
    // У громкости в шаблоне фейдер, у панорамы — ручка.
    assert!(
        files.contains_key("tcp_volthumb.png") && !files.contains_key("tcp_vol_knob_stack.png")
    );
    assert!(
        files.contains_key("tcp_pan_knob_stack.png") && !files.contains_key("tcp_panthumb.png")
    );
}

#[test]
fn buttons_light_up_hover_and_press() {
    let project = Project::starter();
    let files = files(&project);
    let frames = |name: &str| Sliced::new(files[name].clone()).button();
    let [normal, hover, pressed] = frames("track_solo_off.png");
    assert!(
        brightness(&hover) > brightness(&normal),
        "под указателем светлее"
    );
    assert!(brightness(&pressed) < brightness(&normal), "нажатая темнее");
    let near_edge = |name: &str| rgb(frames(name)[0].get_pixel(3, 10));
    let lamp = project.palette.color(Role::Solo);
    assert!(distance(near_edge("track_solo_on.png"), lamp) < 60);
    assert!(distance(near_edge("track_solo_off.png"), lamp) > 120);
}

#[test]
fn shadow_goes_to_an_overlay_outside_the_button() {
    let mut project = Project::starter();
    for skin in &mut project.art.skins {
        if let Shape::Button(button) = &mut skin.shape {
            button.shadow = 2.0;
        }
    }
    let files = files(&project);
    for scale in Scale::ALL {
        let button = files[&path("track_mute_off", scale)].dimensions();
        let Sliced { image, margins } =
            Sliced::new(files[&path("track_mute_off_ol", scale)].clone());
        let [left, top] = [margins.left, margins.top];
        assert!(left > 0 && top > 0 && margins.bottom > top, "{margins:?}");
        let frame = button.0 / 3 + left + margins.right;
        assert_eq!(image.width(), frame * 3);
        assert_eq!(image.height(), button.1 + top + margins.bottom);
        // Внутри кнопки накладка пуста, снизу — тень.
        let inside = image.get_pixel(left + 5, top + 5);
        let below = image.get_pixel(frame / 2, top + button.1);
        assert!(inside[3] == 0 && below[3] > 20, "{inside:?} {below:?}");
    }
    // Без тени накладка не нужна.
    let plain = self::files(&Project::default());
    assert!(!plain.keys().any(|name| name.ends_with("_ol.png")));
}

#[test]
fn knob_turns_from_left_to_right() {
    let mut project = Project::starter();
    project.palette.set(Role::TextBright, Color::new(0, 255, 0));
    let files = files(&project);
    let stack = KnobStack::new(&files["200/tcp_pan_knob_stack.png"]);
    // Где в кадре указатель: средняя координата зелёных точек.
    let pointer: Vec<f32> = stack
        .frames()
        .map(|frame| {
            let green = |pixel: &Rgba<u8>| pixel[1] > 200 && pixel[0] < 120;
            let found = frame.enumerate_pixels().filter(|(.., pixel)| green(pixel));
            let columns: Vec<f32> = found.map(|(x, ..)| x as f32).collect();
            columns.iter().sum::<f32>() / columns.len() as f32
        })
        .collect();
    let middle = pointer[KNOB_FRAMES as usize / 2];
    let center = stack.frame_size().0 as f32 / 2.0 - 0.5;
    assert!((middle - center).abs() < 0.6, "{middle} и {center}");
    assert!(pointer[0] < center - 3.0 && pointer[KNOB_FRAMES as usize - 1] > center + 3.0);
}

#[test]
fn meter_goes_from_low_to_high() {
    let project = Project::starter();
    let files = files(&project);
    let color = |role| project.palette.color(role);
    let vertical = &files["meter_strip_v.png"];
    let band = vertical.width() / 8;
    let lit = |y: u32| rgb(vertical.get_pixel(band, y));
    assert!(distance(lit(vertical.height() - 1), color(Role::MeterLow)) < 10);
    assert!(distance(lit(0), color(Role::MeterHigh)) < 10);
    let horizontal = &files["meter_strip_h.png"];
    let row = horizontal.height() / 8;
    assert!(distance(rgb(horizontal.get_pixel(0, row)), color(Role::MeterLow)) < 10);
    // Чётные полосы — погасший индикатор, нечётные — горящий.
    for pair in 0..4 {
        let sum = |x: u32| {
            rgb(vertical.get_pixel(x, 0))
                .map(u32::from)
                .iter()
                .sum::<u32>()
        };
        assert!(sum(pair * 2 * band) * 2 < sum((pair * 2 + 1) * band));
    }
}

#[test]
fn a_frame_is_fitted_the_way_reaper_does_it() {
    let project = Project::starter();
    let plan = Plan::new(&project);
    let sprites = plan.sprites(Scale::Normal).unwrap();
    let button = &sprites["track_mute_on"];
    assert_eq!(button.frames(), 3);
    let hover = button.frame(1, 20, 20);
    assert_eq!(hover, Sliced::new(button.image.clone()).button()[1]);
    assert_eq!(button.frame(0, 31, 17).dimensions(), (31, 17));
    // Концы жёлоба сохраняются, тянется только середина.
    let groove = &sprites["tcp_volbg"];
    let (width, height) = groove.image.dimensions();
    let long = groove.frame(0, 200, height);
    for y in 0..height {
        for x in 0..groove.margins.left {
            assert_eq!(long.get_pixel(x, y), groove.image.get_pixel(x, y));
            let (far, near) = (199 - x, width - 1 - x);
            assert_eq!(long.get_pixel(far, y), groove.image.get_pixel(near, y));
        }
    }
    assert_eq!(sprites["tcp_pan_knob_stack"].frames(), KNOB_FRAMES);
}

/// Угол жёлоба шириной 14 у вида с таким скруглением: непрозрачность точки.
fn groove_corner(radius: f32) -> u8 {
    let mut project = Project::starter();
    let skin = FaderSkin {
        groove_width: 14.0,
        radius,
        relief: 0.0,
        ..FaderSkin::default()
    };
    let shape = Shape::Fader(skin);
    project.art.skins.push(Skin {
        id: "Поле".into(),
        shape,
    });
    let picture = Picture {
        skin: Some("Поле".into()),
        ..Picture::default()
    };
    project.art.images.insert("tcp_volbg".into(), picture);
    let sprites = Plan::new(&project).sprites(Scale::Normal).unwrap();
    let image = &sprites["tcp_volbg"].image;
    let (center, middle) = (image.width() / 2, image.height() / 2);
    let is_drawn = |x: u32, y: u32| image.get_pixel(x, y)[3] > 0;
    let left = (0..image.width()).find(|x| is_drawn(*x, middle)).unwrap();
    let top = (0..image.height()).find(|y| is_drawn(center, *y)).unwrap();
    image.get_pixel(left, top)[3]
}

#[test]
fn a_groove_is_rounded_as_the_look_says() {
    // Без скругления жёлоб — прямоугольное поле, как панорама у Studio One.
    assert_eq!(groove_corner(0.0), 255);
    let slight = groove_corner(1.0);
    assert!(slight > 128 && slight < 255, "{slight}");
    // Больше половины толщины скруглять нечего.
    assert_eq!(groove_corner(7.0), 0);
    assert_eq!(groove_corner(30.0), 0);
}

#[test]
fn own_pictures_replace_the_skin() {
    let square = |fill: &str| {
        let svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 4 4'>\
             <rect width='4' height='4' fill='{fill}'/></svg>"
        );
        File::new(svg.into_bytes())
    };
    let mut png = Vec::new();
    RgbaImage::from_pixel(2, 2, Rgba([0, 0, 200, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let drawing = Drawing {
        normal: "red".into(),
        pressed: Some("blue".into()),
        ..Drawing::default()
    };
    let mut project = starter_with(
        "track_mute_off",
        Picture {
            file: Some(drawing),
            ..Picture::default()
        },
    );
    project.art.files.insert("red".into(), square("#c80000"));
    project.art.files.insert("blue".into(), File::new(png));
    // Чужой знак перекрашивается в цвет знака кнопки.
    let picture = Picture {
        glyph: Some(Glyph::File("red".into())),
        ink: Some("#00ff00".parse().unwrap()),
        ..Picture::default()
    };
    project.art.images.insert("track_solo_off".into(), picture);
    assert_eq!(project.problems(), []);

    let files = files(&project);
    let center = |name: &str, frame: usize| {
        let image = &Sliced::new(files[name].clone()).button()[frame];
        rgb(image.get_pixel(image.width() / 2, image.height() / 2))
    };
    let red = Color::new(200, 0, 0);
    assert!(distance(center("track_mute_off.png", 0), red) < 6);
    assert!(
        center("track_mute_off.png", 1)[1] > 10,
        "без кадра наведения рисунок светлеет"
    );
    assert!(distance(center("track_mute_off.png", 2), Color::new(0, 0, 200)) < 6);
    assert!(distance(center("150/track_solo_off.png", 0), Color::new(0, 255, 0)) < 6);
}

#[test]
fn transport_status_never_loses_its_background() {
    // Под прозрачной картинкой REAPER не стирает прошлый кадр, и цифры времени
    // ложатся друг на друга. Без картинки он заливает фон цветом элемента.
    let name = "transport_status_bg";
    assert!(!files(&Project::starter()).contains_key("transport_status_bg.png"));
    let picture = Picture {
        face: Some("accent/00".parse().unwrap()),
        ..Picture::default()
    };
    let files = files(&starter_with(name, picture));
    let image = &files["transport_status_bg.png"];
    assert!(image.pixels().all(|pixel| pixel[3] == 255), "{image:?}");
}

#[test]
fn broken_picture_is_named() {
    let drawing = Drawing {
        normal: "moon.svg".into(),
        ..Drawing::default()
    };
    let mut project = starter_with(
        "track_mute_off",
        Picture {
            file: Some(drawing),
            ..Picture::default()
        },
    );
    let broken = File::new(b"<svg".to_vec());
    project.art.files.insert("moon.svg".into(), broken);
    let error = Plan::new(&project).files().unwrap_err().to_string();
    assert!(error.contains("moon.svg"), "{error}");
}

#[test]
fn theme_colors_never_turn_into_service_lines() {
    let mut project = Project::starter();
    let pink = Color::new(255, 0, 255);
    for role in Role::ALL {
        project.palette.set(role, pink);
    }
    let files = files(&project);
    // Внутри рисунка розовый чуть сдвинут: чистый REAPER принял бы за линию.
    let button = &files["track_mute_off.png"];
    assert!(button.pixels().all(|pixel| rgb(pixel) != PINK));
    let strip = &files["meter_strip_v.png"];
    assert!(strip.pixels().all(|pixel| rgb(pixel) != PINK));
}

#[test]
fn a_shared_picture_takes_the_size_of_its_first_element() {
    let mut project = Project::starter();
    let resize = |project: &mut Project, panel: Panel, width: f32| {
        let design = project.panels.get_mut(&panel).unwrap();
        let mute = design
            .elements
            .iter_mut()
            .find(|element| element.id == "mute");
        let props = &mut mute.unwrap().style.props;
        props.insert(Property::Width, Value::Number(width));
    };
    resize(&mut project, Panel::MasterTrack, 40.0);
    assert_eq!(files(&project)["track_mute_on.png"].width(), 60);
    resize(&mut project, Panel::Track, 30.0);
    assert_eq!(files(&project)["track_mute_on.png"].width(), 90);
}

#[test]
fn picture_does_not_cover_the_background_of_a_text() {
    // Картинка сильнее цвета фона, даже если она прозрачна.
    let mut project = Project::starter();
    assert!(files(&project).contains_key("mcp_namebg.png"));
    let mixer = project.panels.get_mut(&Panel::Mixer).unwrap();
    let mut elements = mixer.elements.iter_mut();
    let label = elements.find(|element| element.id == "label").unwrap();
    let track = Value::Paint(Paint::Track { alpha: 255 });
    label.style.rules.push(Rule {
        when: vec![Condition::Flag(Flag::Colored, true)],
        set: Props::from([(Property::Background, track)]),
    });
    assert!(!files(&project).contains_key("mcp_namebg.png"));
    let picture = Picture {
        face: Some(Paint::role(Role::Field)),
        ..Picture::default()
    };
    project.art.images.insert("mcp_namebg".into(), picture);
    assert!(files(&project).contains_key("mcp_namebg.png"), "свой фон");
}
