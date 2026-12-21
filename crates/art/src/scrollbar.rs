//! Прокрутка: полосы, ползунки и кнопки на одной карте 204×238.
//!
//! Места частей постоянны — их задаёт REAPER. Розовые линии рядом с полосами и
//! ползунками отмечают концы, которые не растягиваются.

use catalog::Format;
use image::{Rgba as Pixel, RgbaImage};
use project::{Icon, Paint, Role};

use crate::brush::{ArtError, Brush};
use crate::paint::{Rgba, document, fill, hex, lighten};
use crate::raster::render;
use crate::{Sprite, icons};

const SIZE: (u32, u32) = (204, 238);
/// Толщина полосы, ползунка и сторона кнопки.
const SIDE: f32 = 17.0;
const PINK: Pixel<u8> = Pixel([255, 0, 255, 255]);

/// Отступ ползунка от краёв полосы и длина его закруглённых концов.
const INSET: f32 = 4.0;
const END: u32 = 12;
/// Насколько ползунок светлее под указателем и нажатый.
const STATES: [f32; 3] = [0.0, 0.18, 0.32];

/// Первая кнопка и шаг между кнопками.
const BUTTONS: (f32, f32) = (116.0, 121.0);
const BUTTON_STEP: f32 = 20.0;
/// Знаки кнопок сверху вниз, как их ждёт REAPER.
const SIGNS: [Sign; 6] = [
    Sign::Icon(Icon::Up),
    Sign::Icon(Icon::Left),
    Sign::Icon(Icon::Right),
    Sign::Icon(Icon::Down),
    Sign::Plus,
    Sign::Minus,
];

enum Sign {
    Icon(Icon),
    Plus,
    Minus,
}

impl Sign {
    fn shape(&self) -> &'static str {
        match self {
            Self::Icon(icon) => icons::shape(*icon),
            Self::Plus => r#"<path d="M8 4v8M4 8h8"/>"#,
            Self::Minus => r#"<path d="M4 8h8"/>"#,
        }
    }
}

pub(crate) fn draw(brush: &Brush) -> Result<Sprite, ArtError> {
    let image = match &brush.picture.file {
        Some(drawing) => brush.open(&drawing.normal)?.image(SIZE.0, SIZE.1),
        None => render(&map(brush)),
    };
    Ok(Sprite::plain(Format::Scrollbar, image))
}

fn map(brush: &Brush) -> String {
    let palette = |role| brush.color(Paint::role(role));
    let ground = palette(Role::Ground);
    let (thumb, ink) = (palette(Role::Control), palette(Role::TextQuiet));
    let rect = |(x, y): (f32, f32), (width, height): (f32, f32), radius: f32, color: Rgba| {
        let paint = fill(color);
        format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"{radius}\" {paint}/>"
        )
    };
    let mut content = String::new();
    // Полосы: обычная и под указателем. Правая закрывает и угол под собой.
    for (at, size) in [
        ((0.0, 0.0), (204.0, SIDE * 2.0)),
        ((170.0, 37.0), (SIDE * 2.0, 201.0)),
        // Поле кнопок и места между «плюсом» и «минусом».
        (BUTTONS, (SIDE * 3.0, 117.0)),
        ((143.0, 114.0), (24.0, 4.0)),
        ((163.0, 101.0), (4.0, SIDE)),
    ] {
        content.push_str(&rect(at, size, 0.0, ground));
    }
    let radius = (SIDE - INSET * 2.0) / 2.0;
    for (state, share) in (0u8..).zip(STATES) {
        let shift = f32::from(state) * SIDE;
        let color = lighten(thumb, share);
        // Под ползунком та же полоса: прозрачных точек у него быть не должно.
        let (row, column) = ((0.0, 37.0 + shift), (shift, 91.0));
        content.push_str(&rect(row, (167.0, SIDE), 0.0, ground));
        content.push_str(&rect(column, (SIDE, 147.0), 0.0, ground));
        let inside = SIDE - INSET * 2.0;
        content.push_str(&rect((1.0, row.1 + INSET), (165.0, inside), radius, color));
        content.push_str(&rect(
            (column.0 + INSET, 92.0),
            (inside, 145.0),
            radius,
            color,
        ));

        let ink = hex(lighten(ink, share));
        for (index, sign) in (0u8..).zip(&SIGNS) {
            let (x, y) = (
                BUTTONS.0 + shift,
                BUTTONS.1 + f32::from(index) * BUTTON_STEP,
            );
            // Знак занимает середину кнопки.
            let scale = 0.8;
            let gap = (SIDE - icons::GRID * scale) / 2.0;
            content.push_str(&format!(
                "<g transform=\"translate({} {}) scale({scale})\" fill=\"none\" stroke=\"{ink}\" \
                 stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</g>",
                x + gap,
                y + gap,
                sign.shape()
            ));
        }
    }
    document(SIZE.0 as f32, SIZE.1 as f32, &content)
}

/// Добавляет розовые линии: какие части полос и ползунков не растягиваются.
pub(crate) fn with_marks(mut image: RgbaImage) -> RgbaImage {
    let middle = |from: u32, to: u32| {
        let middle = (from + to) / 2;
        middle..middle + 2
    };
    let horizontal = [
        (35, vec![0..END, 204 - END..204]),
        (89, vec![0..END, middle(0, 167), 167 - END..167]),
    ];
    let vertical = [
        (168, vec![37..37 + END, 238 - END..238]),
        (52, vec![91..91 + END, middle(91, 238), 238 - END..238]),
    ];
    for (y, spans) in horizontal {
        for x in spans.into_iter().flatten() {
            image.put_pixel(x, y, PINK);
        }
    }
    for (x, spans) in vertical {
        for y in spans.into_iter().flatten() {
            image.put_pixel(x, y, PINK);
        }
    }
    image
}
