//! Запись служебных линий: обратное к разбору в `slices`.

use image::{Rgba, RgbaImage, imageops};

use crate::Margins;

const PINK: Rgba<u8> = Rgba([255, 0, 255, 255]);

/// Добавляет вокруг рисунка рамку в один пиксель и отмечает на ней края: у фона
/// они не растягиваются, у накладки — выступают за кнопку.
///
/// Каждый край должен быть не меньше пикселя: по одинокой метке в углу нельзя
/// понять, к какой из двух линий она относится.
pub fn with_margins(image: &RgbaImage, margins: Margins) -> RgbaImage {
    let mut marked = framed(image, (1, 1), (1, 1));
    let (right, bottom) = (marked.width() - 1, marked.height() - 1);
    for x in 0..=margins.left {
        marked.put_pixel(x, 0, PINK);
    }
    for y in 0..=margins.top {
        marked.put_pixel(0, y, PINK);
    }
    for x in 0..=margins.right {
        marked.put_pixel(right - x, bottom, PINK);
    }
    for y in 0..=margins.bottom {
        marked.put_pixel(right, bottom - y, PINK);
    }
    marked
}

/// Отмечает у движка горизонтального фейдера выступы тени слева и справа: в
/// длину движка они не входят.
///
/// Выступ только с одной стороны REAPER 7.84 не узнаёт и рисует служебную строку
/// как часть движка, а одинокую метку в углу можно принять за боковую линию:
/// если выступ есть, с другой стороны он не короче двух пикселей.
pub fn with_side_extent(image: &RgbaImage, left: u32, right: u32) -> RgbaImage {
    let mut marked = framed(image, (0, 0), (0, 1));
    let (last, bottom) = (marked.width() - 1, marked.height() - 1);
    for x in 0..left {
        marked.put_pixel(x, bottom, PINK);
    }
    for x in 0..right {
        marked.put_pixel(last - x, bottom, PINK);
    }
    marked
}

/// То же у движка вертикального фейдера: выступы сверху и снизу.
pub fn with_end_extent(image: &RgbaImage, top: u32, bottom: u32) -> RgbaImage {
    let mut marked = framed(image, (0, 0), (1, 0));
    let (right, last) = (marked.width() - 1, marked.height() - 1);
    for y in 0..top {
        marked.put_pixel(right, y, PINK);
    }
    for y in 0..bottom {
        marked.put_pixel(right, last - y, PINK);
    }
    marked
}

/// Рисунок с прозрачными полями: слева и сверху, справа и снизу.
fn framed(image: &RgbaImage, before: (u32, u32), after: (u32, u32)) -> RgbaImage {
    let (width, height) = image.dimensions();
    let size = (width + before.0 + after.0, height + before.1 + after.1);
    let mut framed = RgbaImage::new(size.0, size.1);
    imageops::replace(&mut framed, image, before.0.into(), before.1.into());
    framed
}

/// Чуть меняет цвета рисунка, которые REAPER принял бы за служебные линии.
pub fn without_marks(image: &mut RgbaImage) {
    for pixel in image.pixels_mut() {
        match pixel.0 {
            [255, 0, 255, _] => pixel[1] = 1,
            [255, 255, 0, _] => pixel[2] = 1,
            _ => {}
        }
    }
}
