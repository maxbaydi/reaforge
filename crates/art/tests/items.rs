//! Вид клипа: картинка, которую REAPER кладёт поверх его цвета.

use std::collections::BTreeMap;

use art::Plan;
use image::RgbaImage;
use project::{File, ItemSkin, Paint, Project, Scale, Shape, Skin, color_key};
use theme_io::Color;

const CLIP: &str = "item_bg";
const SELECTED: &str = "item_bg_sel";
const CLEAR: u8 = 0;
const SOLID: u8 = 255;

fn with(skin: ItemSkin) -> Project {
    let mut project = Project::starter();
    project
        .art
        .skins
        .retain(|skin| !matches!(skin.shape, Shape::Item(_)));
    project.art.skins.push(Skin {
        id: "Клип".into(),
        shape: Shape::Item(skin),
    });
    assert_eq!(project.problems(), []);
    project
}

fn round() -> ItemSkin {
    ItemSkin {
        radius: 6.0,
        ..ItemSkin::default()
    }
}

/// Картинка без служебных линий.
fn sprite(project: &Project, name: &str, scale: Scale) -> RgbaImage {
    let sprites = Plan::for_windows(project).sprites(scale).unwrap();
    sprites[name].image.clone()
}

fn arrange(project: &Project) -> [u8; 4] {
    let key = color_key("col_tr1_bg").unwrap();
    let Color { r, g, b } = project.window_color(key).unwrap();
    [r, g, b, SOLID]
}

fn files(project: &Project) -> BTreeMap<String, RgbaImage> {
    let files = Plan::new(project).files().unwrap().into_iter();
    let files = files.filter(|(path, _)| path.contains(CLIP));
    let decode = |bytes: Vec<u8>| image::load_from_memory(&bytes).unwrap().into_rgba8();
    files.map(|(path, png)| (path, decode(png))).collect()
}

#[test]
fn round_corners_take_the_color_of_the_arrangement() {
    let project = with(round());
    for name in [CLIP, SELECTED] {
        let image = sprite(&project, name, Scale::Normal);
        let (right, bottom) = (image.width() - 1, image.height() - 1);
        for (x, y) in [(0, 0), (right, 0), (0, bottom), (right, bottom)] {
            assert_eq!(image.get_pixel(x, y).0, arrange(&project), "{name} {x} {y}");
        }
        // Внутри картинка прозрачна: там виден цвет самого клипа.
        let middle = image.get_pixel(image.width() / 2, image.height() / 2);
        assert!(middle[3] < 40, "{name}: {middle:?}");
    }
}

#[test]
fn a_plain_clip_has_nothing_at_its_corners() {
    let image = sprite(&with(ItemSkin::default()), CLIP, Scale::Normal);
    assert_eq!(image.get_pixel(0, 0)[3], CLEAR);
}

#[test]
fn a_gap_separates_neighbours() {
    let skin = ItemSkin {
        gap: 1.0,
        ..ItemSkin::default()
    };
    let project = with(skin);
    let image = sprite(&project, CLIP, Scale::Normal);
    let half = image.height() / 2;
    assert_eq!(image.get_pixel(0, half).0, arrange(&project));
    assert_eq!(image.get_pixel(1, half)[3], CLEAR);
}

#[test]
fn the_selected_clip_has_a_frame_of_its_own() {
    let skin = ItemSkin {
        border: Paint::solid(Color::new(1, 2, 3)),
        selected: Paint::solid(Color::new(250, 240, 230)),
        border_width: 2.0,
        relief: 0.0,
        ..ItemSkin::default()
    };
    let project = with(skin);
    let side = |name| {
        let image = sprite(&project, name, Scale::Normal);
        image.get_pixel(0, image.height() / 2).0
    };
    assert_eq!(side(CLIP), [1, 2, 3, SOLID]);
    assert_eq!(side(SELECTED), [250, 240, 230, SOLID]);
}

#[test]
fn the_selected_clip_is_lighter() {
    // Белая вуаль ложится под волну: клип светлеет, волна остаётся тёмной.
    const SHARE: f32 = 0.4;
    let skin = ItemSkin {
        selected_light: SHARE,
        ..round()
    };
    let project = with(skin);
    let middle = |name, scale| {
        let image = sprite(&project, name, scale);
        image.get_pixel(image.width() / 2, image.height() / 2).0
    };
    for scale in Scale::ALL {
        assert_eq!(middle(CLIP, scale)[3], CLEAR);
        let [red, green, blue, veil] = middle(SELECTED, scale);
        assert_eq!([red, green, blue], [255, 255, 255]);
        assert_eq!(veil, (SHARE * 255.0).round() as u8);
    }
    // Уголки остаются цвета аранжировки: вуаль лежит только на клипе.
    let image = sprite(&project, SELECTED, Scale::Normal);
    assert_eq!(image.get_pixel(0, 0).0, arrange(&project));
}

#[test]
fn a_clip_is_not_lighter_until_asked() {
    let project = with(round());
    let image = sprite(&project, SELECTED, Scale::Normal);
    assert_eq!(
        image.get_pixel(image.width() / 2, image.height() / 2)[3],
        CLEAR
    );
}

#[test]
fn files_are_written_for_every_screen_scale() {
    let files = files(&with(round()));
    let names: Vec<&str> = files.keys().map(String::as_str).collect();
    let expected = [
        "150/item_bg.png",
        "150/item_bg_sel.png",
        "200/item_bg.png",
        "200/item_bg_sel.png",
        "item_bg.png",
        "item_bg_sel.png",
    ];
    assert_eq!(names, expected);
    assert!(files["200/item_bg.png"].width() > files["item_bg.png"].width());
}

#[test]
fn a_theme_without_this_look_leaves_clips_alone() {
    let mut project = Project::starter();
    let is_other = |skin: &Skin| !matches!(skin.shape, Shape::Item(_));
    project.art.skins.retain(is_other);
    assert!(files(&project).is_empty());
    // Окно всё равно показывает клип: ему можно дать вид.
    let plan = Plan::for_windows(&project);
    assert!(plan.slots().iter().any(|slot| slot.image == CLIP));
}

#[test]
fn an_own_picture_replaces_the_look() {
    let mut project = Project::starter();
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M0 0h8v8H0z" fill="#ff8800"/></svg>"##;
    let name = project
        .art
        .add_file("clip.svg", File::new(svg.as_bytes().to_vec()));
    project
        .art
        .images
        .entry(CLIP.into())
        .or_default()
        .draw(name);
    assert_eq!(project.problems(), []);
    let image = sprite(&project, CLIP, Scale::Normal);
    assert_eq!(image.get_pixel(3, 3).0, [255, 136, 0, SOLID]);
}
