//! Служебные линии картинок: розовые и жёлтые пиксели по краю.
//!
//! Розовый отрезок от угла задаёт край, который REAPER не растягивает: верхняя
//! линия — левый, нижняя — правый, левая — верхний, правая — нижний. Одна линия
//! может нести оба отрезка. Отрезок, не касающийся углов, наоборот, отмечает
//! растягиваемую часть. Сами линии в рисунок не входят.

use std::ops::Range;

use image::{GenericImageView, Rgba, RgbaImage};

/// Кадры кнопки: обычный, под указателем, нажатый.
const BUTTON_FRAMES: u32 = 3;

/// Картинка меньше этого размера не может нести линии и рисунок.
const MIN_MARKED_SIZE: u32 = 3;

/// Сколько пикселей у каждого края не растягивается.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Margins {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

/// Рисунок без служебных линий и его нерастягиваемые края.
#[derive(Clone, Debug)]
pub struct Sliced {
    pub image: RgbaImage,
    pub margins: Margins,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    None,
    Pink,
    Yellow,
}

impl Mark {
    fn of(pixel: &Rgba<u8>) -> Self {
        match pixel.0 {
            [255, 0, 255, _] => Self::Pink,
            [255, 255, 0, _] => Self::Yellow,
            _ => Self::None,
        }
    }
}

/// Крайняя линия пикселей и соседние с её концами пиксели второй линии.
struct Edge {
    marks: Vec<Mark>,
    /// Продолжается ли метка угла вдоль соседней стороны.
    corner_continues: [bool; 2],
}

impl Edge {
    fn new(marks: Vec<Mark>, corner_continues: [bool; 2]) -> Self {
        Self {
            marks,
            corner_continues,
        }
    }

    fn marked(&self, index: usize) -> bool {
        self.marks[index] != Mark::None
    }

    fn starts_marked(&self) -> bool {
        self.marked(0)
    }

    fn ends_marked(&self) -> bool {
        self.marked(self.marks.len() - 1)
    }

    /// Служебная ли это линия. Одинокая метка в углу относится к линии, только
    /// если не продолжается вдоль соседней стороны.
    fn is_service(&self) -> bool {
        let last = self.marks.len() - 1;
        let inside = (1..last).any(|index| self.marked(index));
        let [start_continues, end_continues] = self.corner_continues;
        inside
            || (self.starts_marked() && !start_continues)
            || (self.ends_marked() && !end_continues)
    }

    /// Нерастягиваемые начало и конец по этой линии.
    fn fixed(&self, content: &Range<usize>) -> (Option<usize>, Option<usize>) {
        let line = &self.marks[content.clone()];
        let run = |marks: &mut dyn Iterator<Item = &Mark>| {
            marks.take_while(|mark| **mark != Mark::None).count()
        };
        if self.starts_marked() || self.ends_marked() {
            return (
                self.starts_marked().then(|| run(&mut line.iter())),
                self.ends_marked().then(|| run(&mut line.iter().rev())),
            );
        }
        let Some(start) = line.iter().position(|mark| *mark == Mark::Pink) else {
            return (None, None);
        };
        let stretched = line[start..]
            .iter()
            .take_while(|mark| **mark == Mark::Pink)
            .count();
        (Some(start), Some(line.len() - start - stretched))
    }
}

impl Sliced {
    pub fn new(image: RgbaImage) -> Self {
        let (width, height) = image.dimensions();
        if width < MIN_MARKED_SIZE || height < MIN_MARKED_SIZE {
            return Self {
                image,
                margins: Margins::default(),
            };
        }
        let (right, bottom) = (width - 1, height - 1);
        let mark = |x: u32, y: u32| Mark::of(image.get_pixel(x, y));
        let marked = |x: u32, y: u32| mark(x, y) != Mark::None;
        let row = |y: u32, inner: u32| {
            Edge::new(
                (0..width).map(|x| mark(x, y)).collect(),
                [marked(0, inner), marked(right, inner)],
            )
        };
        let column = |x: u32, inner: u32| {
            Edge::new(
                (0..height).map(|y| mark(x, y)).collect(),
                [marked(inner, 0), marked(inner, bottom)],
            )
        };
        let service = |edge: Edge| edge.is_service().then_some(edge);
        let top_edge = service(row(0, 1));
        let bottom_edge = service(row(bottom, bottom - 1));
        let left_edge = service(column(0, 1));
        let right_edge = service(column(right, right - 1));

        let columns = content(width, &left_edge, &right_edge);
        let rows = content(height, &top_edge, &bottom_edge);
        let (left_margin, right_margin) = margins(&top_edge, &bottom_edge, &columns);
        let (top_margin, bottom_margin) = margins(&left_edge, &right_edge, &rows);
        let drawing = image.view(
            columns.start as u32,
            rows.start as u32,
            columns.len() as u32,
            rows.len() as u32,
        );
        Self {
            image: drawing.to_image(),
            margins: Margins {
                left: left_margin,
                top: top_margin,
                right: right_margin,
                bottom: bottom_margin,
            },
        }
    }

    /// Кадры кнопки. Остаток от деления ширины на три отбрасывается.
    pub fn button(&self) -> [RgbaImage; BUTTON_FRAMES as usize] {
        let (width, height) = self.image.dimensions();
        let frame = width / BUTTON_FRAMES;
        std::array::from_fn(|index| {
            let x = index as u32 * frame;
            self.image.view(x, 0, frame, height).to_image()
        })
    }
}

/// Часть стороны между служебными линиями.
fn content(length: u32, first: &Option<Edge>, second: &Option<Edge>) -> Range<usize> {
    usize::from(first.is_some())..length as usize - usize::from(second.is_some())
}

/// Края по двум параллельным линиям. Начало задаёт первая линия, конец — вторая;
/// если одной из них нет, оба края берутся с оставшейся.
fn margins(first: &Option<Edge>, second: &Option<Edge>, content: &Range<usize>) -> (u32, u32) {
    let fixed = |edge: &Option<Edge>| {
        edge.as_ref()
            .map_or((None, None), |edge| edge.fixed(content))
    };
    let (from_first, from_second) = (fixed(first), fixed(second));
    let start = if first.is_some() {
        from_first.0
    } else {
        from_second.0
    };
    let end = if second.is_some() {
        from_second.1
    } else {
        from_first.1
    };
    // Свободный отрезок на первой линии задаёт обе стороны сразу.
    let end = end.or(from_first.1);
    (start.unwrap_or(0) as u32, end.unwrap_or(0) as u32)
}
