//! Картинка из чужой темы REAPER становится своим рисунком: целиком, без
//! служебных линий, с теми же неподвижными краями.

use editing::{BorrowError, borrow, change_pictures};
use image::{ImageFormat, Rgba, RgbaImage};
use project::{Drawing, File, Project, Ready};

const PINK: Rgba<u8> = Rgba([255, 0, 255, 255]);
const FRAMES: [Rgba<u8>; 3] = [
    Rgba([200, 30, 30, 255]),
    Rgba([30, 200, 30, 255]),
    Rgba([30, 30, 200, 255]),
];
const IMAGE: &str = "track_mute_off";
/// Длина розовых отрезков по углам.
const EDGE: u32 = 4;

fn png(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// Кнопка REAPER: три кадра в ряд, каждый своего цвета.
fn strip(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width * 3, height, |x, _| FRAMES[(x / width) as usize])
}

/// Та же кнопка в рамке служебных линий, как их рисуют в темах: розовые отрезки
/// от левого верхнего и правого нижнего углов.
fn marked(width: u32, height: u32) -> RgbaImage {
    let inner = strip(width, height);
    let mut image = RgbaImage::new(inner.width() + 2, inner.height() + 2);
    image::imageops::overlay(&mut image, &inner, 1, 1);
    let (right, bottom) = (image.width() - 1, image.height() - 1);
    for step in 0..=EDGE {
        image.put_pixel(step, 0, PINK);
        image.put_pixel(0, step, PINK);
        image.put_pixel(right - step, bottom, PINK);
        image.put_pixel(right, bottom - step, PINK);
    }
    image
}

fn drawing(project: &Project, image: &str) -> Drawing {
    project.art.images[image]
        .file
        .clone()
        .expect("свой рисунок")
}

fn picture(project: &Project, name: &str) -> RgbaImage {
    let file = project.art.files.get(name).expect("файл в проекте");
    image::load_from_memory(file.bytes()).unwrap().to_rgba8()
}

#[test]
fn a_borrowed_picture_is_kept_whole() {
    let mut project = Project::starter();
    let donor = strip(20, 18);
    borrow(&mut project, IMAGE, "Чужая тема", &png(&donor), 2.0).unwrap();
    let drawing = drawing(&project, IMAGE);
    assert_eq!(picture(&project, &drawing.normal), donor);
    let ready = Ready {
        scale: 2.0,
        edges: [0; 4],
    };
    assert_eq!(drawing.ready, Some(ready));
    assert_eq!((drawing.hover, drawing.pressed), (None, None));
    assert!(
        drawing.normal.contains("Чужая тема"),
        "видно, откуда рисунок"
    );
    assert_eq!(project.problems(), []);
}

#[test]
fn service_lines_become_fixed_edges() {
    let mut project = Project::starter();
    borrow(&mut project, IMAGE, "Тема", &png(&marked(20, 18)), 1.0).unwrap();
    let drawing = drawing(&project, IMAGE);
    assert_eq!(picture(&project, &drawing.normal), strip(20, 18));
    let ready = drawing.ready.expect("готовая картинка");
    assert_eq!(ready.edges, [EDGE; 4]);
    assert_eq!(ready.scale, 1.0);
}

#[test]
fn another_theme_replaces_the_picture_and_leaves_no_old_file() {
    let mut project = Project::starter();
    let before = project.art.files.len();
    borrow(&mut project, IMAGE, "Первая", &png(&strip(20, 18)), 1.0).unwrap();
    borrow(&mut project, IMAGE, "Вторая", &png(&strip(24, 24)), 1.0).unwrap();
    let drawing = drawing(&project, IMAGE);
    assert_eq!(picture(&project, &drawing.normal).dimensions(), (72, 24));
    assert_eq!(project.art.files.len(), before + 1);
    assert!(!project.art.files.keys().any(|name| name.contains("Первая")));
}

#[test]
fn one_state_does_not_touch_another() {
    let mut project = Project::starter();
    borrow(&mut project, IMAGE, "Тема", &png(&strip(20, 18)), 1.0).unwrap();
    assert!(!project.art.images.contains_key("track_mute_on"));
}

#[test]
fn the_same_picture_twice_changes_nothing() {
    let mut project = Project::starter();
    borrow(&mut project, IMAGE, "Тема", &png(&strip(20, 18)), 1.0).unwrap();
    let once = project.clone();
    borrow(&mut project, IMAGE, "Тема", &png(&strip(20, 18)), 1.0).unwrap();
    assert_eq!(project, once);
}

#[test]
fn a_broken_picture_changes_nothing() {
    let mut project = Project::starter();
    let before = project.clone();
    let result = borrow(&mut project, IMAGE, "Тема", "не картинка".as_bytes(), 1.0);
    assert!(
        matches!(result, Err(BorrowError::Unreadable(_))),
        "{result:?}"
    );
    assert_eq!(project, before);
}

#[test]
fn an_own_drawing_over_a_borrowed_one_is_not_a_reaper_picture() {
    let mut project = Project::starter();
    borrow(&mut project, IMAGE, "Тема", &png(&strip(20, 18)), 2.0).unwrap();
    assert!(drawing(&project, IMAGE).ready.is_some());
    // Свой файл или вырезка с эталона — один кадр, а не лента из трёх.
    let own = project
        .art
        .add_file("свой.png", File::new(png(&strip(8, 8))));
    change_pictures(&mut project, &[IMAGE.to_owned()], |picture| {
        picture.draw(own.clone());
    });
    let drawn = drawing(&project, IMAGE);
    assert_eq!(drawn.normal, own);
    assert_eq!(drawn.ready, None);
}
