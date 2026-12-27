//! Действия с цветами.

/// Красный, зелёный, синий и непрозрачность.
pub(crate) type Rgba = [u8; 4];

pub(crate) const WHITE: Rgba = [255, 255, 255, 255];
pub(crate) const BLACK: Rgba = [0, 0, 0, 255];

/// Яркость, с которой на цвете лучше виден тёмный знак.
const BRIGHT: f32 = 0.5;
/// Насколько тёмный знак темнее своего фона.
const DARK_INK: f32 = 0.82;

/// Доля `share` второго цвета в первом. Непрозрачность остаётся от первого.
pub(crate) fn mix(color: Rgba, other: Rgba, share: f32) -> Rgba {
    let part = |a: u8, b: u8| {
        let (a, b) = (f32::from(a), f32::from(b));
        (a + (b - a) * share.clamp(0.0, 1.0)).round() as u8
    };
    [
        part(color[0], other[0]),
        part(color[1], other[1]),
        part(color[2], other[2]),
        color[3],
    ]
}

pub(crate) fn lighten(color: Rgba, share: f32) -> Rgba {
    mix(color, WHITE, share)
}

pub(crate) fn darken(color: Rgba, share: f32) -> Rgba {
    mix(color, BLACK, share)
}

pub(crate) fn fade(color: Rgba, opacity: f32) -> Rgba {
    let alpha = f32::from(color[3]) * opacity.clamp(0.0, 1.0);
    [color[0], color[1], color[2], alpha.round() as u8]
}

/// Цвет знака, который читается на этом фоне.
pub(crate) fn ink_on(face: Rgba) -> Rgba {
    let [r, g, b, _] = face.map(|part| f32::from(part) / 255.0);
    if 0.299 * r + 0.587 * g + 0.114 * b > BRIGHT {
        darken(face, DARK_INK)
    } else {
        WHITE
    }
}

pub(crate) fn hex([r, g, b, _]: Rgba) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub(crate) fn opacity(color: Rgba) -> f32 {
    f32::from(color[3]) / 255.0
}

/// Заливка фигуры SVG.
pub(crate) fn fill(color: Rgba) -> String {
    format!(
        "fill=\"{}\" fill-opacity=\"{}\"",
        hex(color),
        opacity(color)
    )
}

/// Обводка фигуры SVG.
pub(crate) fn stroke(color: Rgba, width: f32) -> String {
    format!(
        "fill=\"none\" stroke=\"{}\" stroke-opacity=\"{}\" stroke-width=\"{width}\"",
        hex(color),
        opacity(color)
    )
}

/// Линейный градиент SVG. `along` — его направление: конец вектора в долях
/// фигуры.
pub(crate) fn gradient(id: &str, along: (f32, f32), stops: &[(f32, Rgba)]) -> String {
    let stops: String = stops
        .iter()
        .map(|(offset, color)| {
            let (hex, opacity) = (hex(*color), opacity(*color));
            format!("<stop offset=\"{offset}\" stop-color=\"{hex}\" stop-opacity=\"{opacity}\"/>")
        })
        .collect();
    let (x, y) = along;
    format!(
        "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"{x}\" y2=\"{y}\">{stops}</linearGradient>"
    )
}

/// Стороны прямоугольника, у которых углы не скругляются.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Flat {
    pub left: bool,
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
}

/// Прямоугольник со скруглением, от краёв которого отступают внутрь.
pub(crate) struct Rect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub flat: Flat,
}

impl Rect {
    /// Фигура SVG, отступившая внутрь на столько пикселей.
    pub fn draw(&self, inward: f32, paint: &str) -> String {
        let side = |length: f32| (length - inward * 2.0).max(0.0);
        let (x, y) = (self.left + inward, self.top + inward);
        let (width, height) = (side(self.width), side(self.height));
        let radius = (self.radius - inward).max(0.0);
        if self.flat == Flat::default() {
            return format!(
                "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"{radius}\" {paint}/>"
            );
        }
        let radius = radius.min(width.min(height) / 2.0);
        let Flat {
            left,
            top,
            right,
            bottom,
        } = self.flat;
        // Угол скруглён, пока свободны обе его стороны.
        let round = |first: bool, second: bool| if first || second { 0.0 } else { radius };
        let corners = [
            round(top, right),
            round(right, bottom),
            round(bottom, left),
            round(left, top),
        ];
        let (far, low) = (x + width, y + height);
        // По часовой стрелке от левого верхнего угла: конец стороны и поворот.
        let turns = [
            (far - corners[0], y, far, y + corners[0]),
            (far, low - corners[1], far - corners[1], low),
            (x + corners[2], low, x, low - corners[2]),
            (x, y + corners[3], x + corners[3], y),
        ];
        let mut path = format!("M{} {y}", x + corners[3]);
        for (radius, (to_x, to_y, after_x, after_y)) in corners.into_iter().zip(turns) {
            path.push_str(&format!("L{to_x} {to_y}"));
            if radius > 0.0 {
                path.push_str(&format!("A{radius} {radius} 0 0 1 {after_x} {after_y}"));
            }
        }
        format!("<path d=\"{path}Z\" {paint}/>")
    }
}

/// Документ SVG размером в пиксели.
pub(crate) fn document(width: f32, height: f32, content: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">{content}</svg>"
    )
}
