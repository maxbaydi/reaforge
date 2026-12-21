//! Значок программы: из одного рисунка — окно, ресурс Windows, установщик и
//! меню Linux.

use std::io::Cursor;

use image::ExtendedColorType::Rgba8;
use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::codecs::png::PngEncoder;
use image::{ImageEncoder, ImageResult};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

pub const SVG: &str = include_str!("../assets/icon.svg");

/// Размеры, которые показывает Windows: от списка файлов до крупных значков.
pub const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

/// Точки квадрата со стороной `side`: красный, зелёный, синий, непрозрачность.
pub fn rgba(side: u32) -> Vec<u8> {
    let tree = Tree::from_str(SVG, &Options::default(), &Resolvers::default())
        .expect("рисунок входит в программу и проверен тестом");
    let mut canvas = Pixmap::new(side, side).expect("сторона значка больше нуля");
    let scale = side as f32 / tree.size().width();
    let transform = Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut canvas.as_mut());
    canvas.take_demultiplied()
}

pub fn png(side: u32) -> ImageResult<Vec<u8>> {
    let mut file = Vec::new();
    PngEncoder::new(&mut file).write_image(&rgba(side), side, side, Rgba8)?;
    Ok(file)
}

/// Файл `.ico` со всеми размерами.
pub fn ico() -> ImageResult<Vec<u8>> {
    let frames = SIZES.map(|side| IcoFrame::as_png(&rgba(side), side, side, Rgba8));
    let frames = frames.into_iter().collect::<ImageResult<Vec<_>>>()?;
    let mut file = Cursor::new(Vec::new());
    IcoEncoder::new(&mut file).encode_images(&frames)?;
    Ok(file.into_inner())
}
