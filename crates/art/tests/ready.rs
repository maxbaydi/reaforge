//! Готовая картинка REAPER, взятая из другой темы: рисуется как есть, в размере
//! своего масштаба, с теми же неподвижными краями.

use art::{KNOB_FRAMES, Plan, Slot, Sprite};
use catalog::{Axis, Format};
use image::{ImageFormat, Rgba, RgbaImage};
use project::{Drawing, File, Picture, Project, Ready, Scale};

const COLORS: [Rgba<u8>; 5] = [
    Rgba([200, 30, 30, 255]),
    Rgba([30, 200, 30, 255]),
    Rgba([30, 30, 200, 255]),
    Rgba([200, 200, 30, 255]),
    Rgba([30, 200, 200, 255]),
];

fn png(image: &RgbaImage) -> File {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    File::new(bytes.into_inner())
}

/// Кадры разного цвета в ряд или друг под другом.
fn frames(count: u32, width: u32, height: u32, axis: Axis) -> RgbaImage {
    match axis {
        Axis::Horizontal => {
            RgbaImage::from_fn(width * count, height, |x, _| COLORS[(x / width) as usize])
        }
        Axis::Vertical => {
            RgbaImage::from_fn(width, height * count, |_, y| COLORS[(y / height) as usize])
        }
    }
}

/// Первая картинка шаблона такого вида.
fn slot(format: impl Fn(Format) -> bool) -> Slot {
    let plan = Plan::new(&Project::starter());
    let found = plan.slots().iter().find(|slot| format(slot.format));
    found.expect("такая картинка в шаблоне есть").clone()
}

/// Картинка шаблона, нарисованная готовой картинкой такого масштаба.
fn sprite(slot: &Slot, image: &RgbaImage, ready: Ready, scale: Scale) -> Sprite {
    let mut project = Project::starter();
    let name = project.art.add_file("donor.png", png(image));
    let drawing = Drawing {
        normal: name,
        ready: Some(ready),
        ..Drawing::default()
    };
    let picture = Picture {
        file: Some(drawing),
        ..Picture::default()
    };
    project.art.images.insert(slot.image.clone(), picture);
    assert_eq!(project.problems(), []);
    let plan = Plan::new(&project);
    let slot = plan.slots().iter().find(|own| own.image == slot.image);
    plan.sprite(slot.unwrap(), scale)
        .expect("картинка рисуется")
}

fn whole(scale: f32) -> Ready {
    Ready {
        scale,
        edges: [0; 4],
    }
}

#[test]
fn at_its_own_scale_the_picture_is_kept_to_the_pixel() {
    let slot = slot(|format| format == Format::Button);
    let donor = frames(3, 21, 17, Axis::Horizontal);
    let large = sprite(&slot, &donor, whole(2.0), Scale::Double);
    assert_eq!(large.image, donor);
    for (index, color) in COLORS.iter().take(3).enumerate() {
        assert_eq!(large.cell(index as u32).get_pixel(10, 8), color);
    }
}

#[test]
fn other_scales_shrink_it_and_keep_whole_frames() {
    let slot = slot(|format| format == Format::Button);
    let donor = frames(3, 21, 17, Axis::Horizontal);
    let normal = sprite(&slot, &donor, whole(2.0), Scale::Normal);
    // 21 пиксель при 200 % — это 10,5 при 100 %: кадр округляется, а не лента.
    assert_eq!(normal.image.dimensions(), (33, 9));
    assert_eq!(normal.cell(2).get_pixel(5, 4), &COLORS[2]);
    let small = frames(3, 10, 8, Axis::Horizontal);
    let grown = sprite(&slot, &small, whole(1.0), Scale::Double);
    assert_eq!(grown.image.dimensions(), (60, 16));
}

#[test]
fn fixed_edges_follow_the_scale() {
    let slot = slot(|format| format == Format::Backdrop);
    let donor = RgbaImage::from_pixel(40, 30, COLORS[0]);
    let ready = Ready {
        scale: 2.0,
        edges: [4, 6, 8, 1],
    };
    let margins = |scale| {
        let margins = sprite(&slot, &donor, ready, scale).margins;
        [margins.left, margins.top, margins.right, margins.bottom]
    };
    assert_eq!(margins(Scale::Double), [4, 6, 8, 1]);
    assert_eq!(margins(Scale::Normal), [2, 3, 4, 1], "край не исчезает");
    // Фон остаётся в своём размере: растянет его REAPER.
    let normal = sprite(&slot, &donor, ready, Scale::Normal);
    assert_eq!(normal.image.dimensions(), (20, 15));
}

#[test]
fn a_knob_strip_of_any_length_gives_every_turn() {
    let slot = slot(|format| format == Format::Knob);
    for axis in [Axis::Vertical, Axis::Horizontal] {
        let donor = frames(5, 24, 24, axis);
        let knob = sprite(&slot, &donor, whole(2.0), Scale::Normal);
        assert_eq!(knob.image.dimensions(), (12, 12 * KNOB_FRAMES), "{axis:?}");
        let color = |frame: u32| *knob.cell(frame).get_pixel(6, 6);
        assert_eq!(color(0), COLORS[0], "{axis:?}");
        assert_eq!(color(KNOB_FRAMES / 2), COLORS[2], "{axis:?}");
        assert_eq!(color(KNOB_FRAMES - 1), COLORS[4], "{axis:?}");
    }
}

#[test]
fn a_thumb_keeps_its_overhang() {
    let slot = slot(|format| format == Format::Thumb(Axis::Horizontal));
    let donor = RgbaImage::from_pixel(40, 20, COLORS[1]);
    let ready = Ready {
        scale: 2.0,
        edges: [6, 0, 6, 0],
    };
    let thumb = sprite(&slot, &donor, ready, Scale::Normal);
    assert_eq!(thumb.image.dimensions(), (20, 10));
    assert_eq!(thumb.margins.left, 3);
}

#[test]
fn a_meter_strip_keeps_whole_bands() {
    let slot = slot(|format| format == Format::Strip(Axis::Vertical));
    let frames_in_strip = sprite(&slot, &RgbaImage::new(8, 8), whole(1.0), Scale::Normal).frames();
    let donor = RgbaImage::from_pixel(frames_in_strip * 5, 200, COLORS[3]);
    let strip = sprite(&slot, &donor, whole(2.0), Scale::Normal);
    // Полоса 5 пикселей при 200 % — это 2,5 при 100 %: округляется полоса.
    assert_eq!(strip.image.dimensions(), (frames_in_strip * 3, 100));
}
