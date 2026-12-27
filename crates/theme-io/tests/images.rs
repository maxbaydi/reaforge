//! Картинки темы: служебные линии, кадры кнопок и ленты ручек.
//!
//! Правила — <https://www.reaper.fm/sdk/walter/images.php>.

use image::{Rgba, RgbaImage};
use theme_io::{KnobStack, Margins, Sliced, with_end_extent, with_margins, with_side_extent};

const PINK: Rgba<u8> = Rgba([255, 0, 255, 255]);
const YELLOW: Rgba<u8> = Rgba([255, 255, 0, 255]);
const GREY: Rgba<u8> = Rgba([40, 40, 40, 255]);

fn canvas(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_pixel(width, height, GREY)
}

fn paint(image: &mut RgbaImage, color: Rgba<u8>, pixels: impl IntoIterator<Item = (u32, u32)>) {
    for (x, y) in pixels {
        image.put_pixel(x, y, color);
    }
}

/// Лента, в которой номер кадра записан красным каналом.
fn numbered_stack(width: u32, height: u32, frame_at: impl Fn(u32, u32) -> u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        Rgba([frame_at(x, y) as u8, 0, 0, 255])
    })
}

fn frame_numbers(stack: &KnobStack) -> Vec<u8> {
    stack
        .frames()
        .map(|frame| frame.get_pixel(0, 0)[0])
        .collect()
}

#[test]
fn image_without_markers_is_kept_whole() {
    let sliced = Sliced::new(canvas(60, 20));
    assert_eq!(sliced.image.dimensions(), (60, 20));
    assert_eq!(sliced.margins, Margins::default());
    assert_eq!(Sliced::new(canvas(2, 2)).image.dimensions(), (2, 2));
}

#[test]
fn ring_of_markers_sets_all_margins() {
    // Как `mcp_volbg`: рамка 26×22 с отрезками от левого верхнего и правого
    // нижнего углов.
    let mut image = canvas(26, 22);
    paint(&mut image, PINK, (0..12).map(|x| (x, 0)));
    paint(&mut image, PINK, (14..26).map(|x| (x, 21)));
    paint(&mut image, PINK, (0..10).map(|y| (0, y)));
    paint(&mut image, PINK, (12..22).map(|y| (25, y)));
    let sliced = Sliced::new(image);
    assert_eq!(sliced.image.dimensions(), (24, 20));
    let expected = Margins {
        left: 11,
        right: 11,
        top: 9,
        bottom: 9,
    };
    assert_eq!(sliced.margins, expected);
}

#[test]
fn one_line_can_carry_both_margins() {
    // Как `mcp_volthumb`: размечен только правый столбец.
    let mut image = canvas(24, 53);
    paint(&mut image, PINK, (0..5).chain(48..53).map(|y| (23, y)));
    let sliced = Sliced::new(image);
    assert_eq!(sliced.image.dimensions(), (23, 53));
    let expected = Margins {
        top: 5,
        bottom: 5,
        ..Margins::default()
    };
    assert_eq!(sliced.margins, expected);
}

#[test]
fn free_standing_run_marks_the_stretched_part() {
    // Как `scrollbar`: углы пустые, розовый отрезок тянется, остальное — нет.
    let mut image = canvas(12, 4);
    paint(&mut image, PINK, (4..7).map(|x| (x, 0)));
    let margins = Sliced::new(image).margins;
    assert_eq!((margins.left, margins.right), (4, 5));
}

#[test]
fn yellow_corner_still_anchors_the_run() {
    // Как `tcp_labelBlock_bg`: `YPPP…` — закруглённый край не тянется.
    let mut image = canvas(30, 10);
    paint(&mut image, YELLOW, [(0, 0), (29, 9)]);
    paint(&mut image, PINK, (1..13).map(|x| (x, 0)));
    paint(&mut image, PINK, (20..29).map(|x| (x, 9)));
    let margins = Sliced::new(image).margins;
    assert_eq!((margins.left, margins.right), (13, 10));
}

#[test]
fn button_has_three_frames() {
    let button = Sliced::new(numbered_stack(60, 20, |x, _| x / 20)).button();
    assert_eq!(
        button.each_ref().map(|frame| frame.get_pixel(0, 0)[0]),
        [0, 1, 2]
    );
    assert_eq!(button[2].dimensions(), (20, 20));
    // Лишний пиксель ширины встречается у картинок `_ol` и отбрасывается.
    assert_eq!(Sliced::new(canvas(62, 20)).button()[0].width(), 20);
}

#[test]
fn vertical_knob_stack() {
    let stack = KnobStack::new(&numbered_stack(20, 500, |_, y| y / 20));
    assert_eq!((stack.frame_size(), stack.len()), ((20, 20), 25));
    assert_eq!(frame_numbers(&stack), (0..25).collect::<Vec<u8>>());
}

#[test]
fn horizontal_knob_stack() {
    // `mcp_vol_knob_stack` темы ReaTools: 48×16. На ней падал исходный код.
    let stack = KnobStack::new(&numbered_stack(48, 16, |x, _| x / 16));
    assert_eq!((stack.frame_size(), stack.len()), ((16, 16), 3));
    assert_eq!(frame_numbers(&stack), [0, 1, 2]);
}

#[test]
fn pink_line_sets_the_length_of_a_knob_frame() {
    // Кадры 60×32 с розовым отрезком на левой линии.
    let mut image = numbered_stack(61, 1 + 32 * 5, |_, y| y.saturating_sub(1) / 32);
    paint(&mut image, PINK, (0..=32).map(|y| (0, y)));
    paint(&mut image, PINK, [(1, 0)]);
    let stack = KnobStack::new(&image);
    assert_eq!((stack.frame_size(), stack.len()), ((60, 32), 5));
    assert_eq!(frame_numbers(&stack), [0, 1, 2, 3, 4]);
}

#[test]
fn uneven_knob_stack_drops_the_remainder() {
    let stack = KnobStack::new(&canvas(30, 22));
    assert_eq!((stack.frame_size(), stack.len()), ((22, 22), 1));
}

#[test]
fn written_lines_are_read_back() {
    let drawing = canvas(20, 12);
    let margins = Margins {
        left: 3,
        top: 1,
        right: 5,
        bottom: 4,
    };
    let read = Sliced::new(with_margins(&drawing, margins));
    assert_eq!(read.margins, margins);
    assert_eq!(read.image, drawing);
}

#[test]
fn thumb_extents_are_read_back() {
    let drawing = canvas(20, 12);
    let read = Sliced::new(with_side_extent(&drawing, 3, 3));
    assert_eq!((read.margins.left, read.margins.right), (3, 3));
    assert_eq!(read.image, drawing);
    let read = Sliced::new(with_end_extent(&drawing, 2, 2));
    assert_eq!((read.margins.top, read.margins.bottom), (2, 2));
    assert_eq!(read.image, drawing);
    // Выступы бывают разными: за движком с заливкой тянется полоса.
    let read = Sliced::new(with_side_extent(&drawing, 9, 2));
    assert_eq!((read.margins.left, read.margins.right), (9, 2));
    let read = Sliced::new(with_end_extent(&drawing, 2, 7));
    assert_eq!((read.margins.top, read.margins.bottom), (2, 7));
}
