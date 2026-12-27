//! Картинки в любом месте панели и способы уложить свой рисунок.

use std::collections::BTreeMap;

use art::{Plan, Sprite};
use catalog::{Format, Panel, Property};
use image::{ImageFormat, Rgba, RgbaImage};
use project::{Custom, Drawing, Element, File, Fit, Picture, Project, Scale, Style, Value};
use theme_io::Margins;

const IMAGE: &str = "mcp_custom_wood";
const RED: Rgba<u8> = Rgba([200, 30, 30, 255]);
const BLUE: Rgba<u8> = Rgba([30, 30, 200, 255]);
const CLEAR: Rgba<u8> = Rgba([0, 0, 0, 0]);

/// Тема с картинкой 40 × 20 в полосе микшера.
fn project(drawing: Option<Drawing>) -> Project {
    let mut project = Project::starter();
    let props = [(Property::Width, 40.0), (Property::Height, 20.0)];
    let props = props.map(|(side, length)| (side, Value::Number(length)));
    let element = Element {
        id: "custom.wood".into(),
        custom: Some(Custom {
            picture: true,
            ..Custom::default()
        }),
        style: Style {
            props: props.into(),
            rules: Vec::new(),
        },
    };
    let mixer = project.panels.get_mut(&Panel::Mixer).expect("микшер");
    mixer.elements.insert(0, element);
    if let Some(drawing) = drawing {
        // Рисунок 10 × 10: левая половина красная, правая синяя.
        let half = |x, _| if x < 5 { RED } else { BLUE };
        let mut bytes = std::io::Cursor::new(Vec::new());
        let image = RgbaImage::from_fn(10, 10, half);
        image.write_to(&mut bytes, ImageFormat::Png).expect("PNG");
        project
            .art
            .files
            .insert("wood.png".into(), File::new(bytes.into_inner()));
        let picture = Picture {
            file: Some(Drawing {
                normal: "wood.png".into(),
                ..drawing
            }),
            ..Picture::default()
        };
        project.art.images.insert(IMAGE.into(), picture);
    }
    assert_eq!(project.problems(), []);
    project
}

fn fitted(fit: Fit) -> Sprite {
    let drawing = Drawing {
        fit,
        ..Drawing::default()
    };
    sprite(&project(Some(drawing)), Scale::Normal)
}

fn sprite(project: &Project, scale: Scale) -> Sprite {
    let mut sprites: BTreeMap<String, Sprite> =
        Plan::new(project).sprites(scale).expect("рисуется");
    sprites.remove(IMAGE).expect("картинка есть в теме")
}

#[test]
fn a_new_picture_is_seen_at_once() {
    let sprite = sprite(&project(None), Scale::Normal);
    assert_eq!(sprite.format, Format::Backdrop);
    let middle = (sprite.image.width() / 2, sprite.image.height() / 2);
    assert_eq!(sprite.image.get_pixel(middle.0, middle.1)[3], 255);
}

#[test]
fn the_drawing_is_stretched_by_default() {
    assert_eq!(Fit::default(), Fit::Stretch);
    let image = fitted(Fit::Stretch).image;
    assert_eq!(image.dimensions(), (40, 20));
    assert_eq!(
        (*image.get_pixel(5, 10), *image.get_pixel(35, 10)),
        (RED, BLUE)
    );
}

#[test]
fn the_drawing_may_fit_inside() {
    // Квадрат 20 × 20 посередине места 40 × 20.
    let image = fitted(Fit::Contain).image;
    assert_eq!(*image.get_pixel(4, 10), CLEAR);
    assert_eq!(
        (*image.get_pixel(13, 10), *image.get_pixel(27, 10)),
        (RED, BLUE)
    );
    assert_eq!(*image.get_pixel(35, 10), CLEAR);
}

#[test]
fn the_drawing_may_cover_the_place() {
    // Квадрат 40 × 40: сверху и снизу лишнее срезано, стороны не искажены.
    let image = fitted(Fit::Cover).image;
    assert_eq!(image.dimensions(), (40, 20));
    assert_eq!(
        (*image.get_pixel(3, 1), *image.get_pixel(36, 18)),
        (RED, BLUE)
    );
}

#[test]
fn a_texture_repeats_in_its_own_size() {
    let image = fitted(Fit::Tile).image;
    let row: Vec<_> = [2, 7, 12, 17, 22, 27]
        .map(|x| *image.get_pixel(x, 15))
        .into();
    assert_eq!(row, [RED, BLUE, RED, BLUE, RED, BLUE]);
    // На крупном экране точки текстуры крупнее вместе со всей темой.
    let drawing = Drawing {
        fit: Fit::Tile,
        ..Drawing::default()
    };
    let large = sprite(&project(Some(drawing)), Scale::Double).image;
    assert_eq!(large.dimensions(), (80, 40));
    let row = [4, 14, 24, 34].map(|x| *large.get_pixel(x, 30));
    assert_eq!(row, [RED, BLUE, RED, BLUE]);
}

#[test]
fn edges_may_be_kept_from_stretching() {
    let drawing = Drawing {
        edge: 4.0,
        ..Drawing::default()
    };
    let project = project(Some(drawing));
    let edges = |side| Margins {
        left: side,
        top: side,
        right: side,
        bottom: side,
    };
    assert_eq!(sprite(&project, Scale::Normal).margins, edges(4));
    assert_eq!(sprite(&project, Scale::Double).margins, edges(8));
}

#[test]
fn an_edge_never_takes_the_whole_picture() {
    // Середине, которую REAPER растягивает, нужно хоть что-то.
    let drawing = Drawing {
        edge: 50.0,
        ..Drawing::default()
    };
    let margins = sprite(&project(Some(drawing)), Scale::Normal).margins;
    assert_eq!((margins.top, margins.left), (9, 9));
}

#[test]
fn usual_values_are_not_written() {
    let text = project(Some(Drawing::default())).to_json();
    assert!(!text.contains("\"fit\"") && !text.contains("\"edge\""));
    let drawing = Drawing {
        fit: Fit::Tile,
        edge: 3.0,
        ..Drawing::default()
    };
    let project = project(Some(drawing));
    let text = project.to_json();
    assert!(text.contains(r#""fit": "tile""#), "{text}");
    assert_eq!(Project::from_json(&text).expect("читается"), project);
}

#[test]
fn a_groove_can_stretch_its_drawing_as_a_whole() {
    let margins = |whole: bool| {
        let mut project = project(Some(Drawing::default()));
        let picture = Picture {
            file: Some(Drawing {
                normal: "wood.png".into(),
                whole,
                ..Drawing::default()
            }),
            ..Picture::default()
        };
        let images = &mut project.art.images;
        images.insert("mcp_volbg".into(), picture);
        assert_eq!(project.problems(), []);
        let sprites = Plan::new(&project).sprites(Scale::Normal);
        sprites.expect("рисуется")["mcp_volbg"].margins
    };
    // Обычно тянется одна середина: концы жёлоба остаются собой.
    assert_ne!(margins(false), Margins::default());
    assert_eq!(margins(true), Margins::default());
}
