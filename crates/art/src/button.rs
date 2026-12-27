//! Кнопка: три кадра и тень под ними.

use catalog::{Axis, Format};
use image::{GenericImageView, Rgba as Pixel, RgbaImage, imageops};
use project::{ButtonSkin, Glyph};
use theme_io::Margins;

use crate::brush::{ArtError, Brush, tinted};
use crate::icons;
use crate::paint::{
    BLACK, Flat, Rect, Rgba, WHITE, darken, document, fade, fill, gradient, hex, ink_on, lighten,
    opacity, stroke,
};
use crate::sprite::{Overlay, Sprite, join};

/// Насколько переход цвета сверху вниз заметен при полном объёме.
const SHADE: f32 = 0.3;
/// Непрозрачность блика у верхнего края при полном объёме.
const GLOSS: f32 = 0.45;
const SHADOW_OPACITY: f32 = 0.55;
/// Какую часть сетки занимает сам знак: остальное — поля.
const GLYPH_SPAN: f32 = 11.0;
/// Высота прописной буквы и средняя ширина знака в долях размера шрифта.
const CAP_HEIGHT: f32 = 0.7;
const LETTER_WIDTH: f32 = 0.66;
/// Сколько ширины кнопки может занять надпись.
const TEXT_SPAN: f32 = 0.84;

#[derive(Clone, Copy, PartialEq)]
enum Frame {
    Normal,
    Hover,
    Pressed,
}

const FRAMES: [Frame; 3] = [Frame::Normal, Frame::Hover, Frame::Pressed];

pub(crate) fn draw(brush: &Brush) -> Result<Sprite, ArtError> {
    let skin: ButtonSkin = brush.skin();
    if let Some(drawing) = &brush.picture.file {
        let picture = |file: &str| Ok(brush.open(file)?.image(brush.width, brush.height));
        let normal = picture(&drawing.normal)?;
        let other = |file: &Option<String>, share: f32| match file {
            Some(file) => picture(file),
            None => Ok(tinted(&normal, share)),
        };
        let hover = other(&drawing.hover, skin.hover)?;
        let pressed = other(&drawing.pressed, -skin.press)?;
        let image = join(&[normal, hover, pressed], Axis::Horizontal);
        return Ok(Sprite::plain(Format::Button, image));
    }

    let look = Look::new(brush, &skin);
    let extent = look.extent();
    let frames: Vec<RgbaImage> = FRAMES
        .into_iter()
        .map(|frame| look.frame(frame, extent))
        .collect::<Result<_, _>>()?;
    let inside = |frame: &RgbaImage| {
        let view = frame.view(extent.left, extent.top, brush.width, brush.height);
        view.to_image()
    };
    let buttons: Vec<RgbaImage> = frames.iter().map(inside).collect();
    let mut sprite = Sprite::plain(Format::Button, join(&buttons, Axis::Horizontal));
    if extent != Margins::default() {
        let outside = |mut frame: RgbaImage| {
            for y in extent.top..extent.top + brush.height {
                for x in extent.left..extent.left + brush.width {
                    frame.put_pixel(x, y, Pixel([0; 4]));
                }
            }
            frame
        };
        let shadows: Vec<RgbaImage> = frames.into_iter().map(outside).collect();
        sprite.overlay = Some(Overlay {
            image: join(&shadows, Axis::Horizontal),
            extent,
        });
    }
    Ok(sprite)
}

/// Кнопка с подставленными цветами.
struct Look<'a> {
    brush: &'a Brush<'a>,
    skin: &'a ButtonSkin,
    face: Rgba,
    ink: Rgba,
    glyph: Glyph,
}

impl<'a> Look<'a> {
    fn new(brush: &'a Brush, skin: &'a ButtonSkin) -> Self {
        let picture = &brush.picture;
        let lamp = brush
            .preset
            .lamp
            .map(|role| brush.palette.rgba(project::Paint::role(role)));
        let lamp = lamp.flatten();
        let own_face = picture.face.map(|face| brush.color(face));
        let (face, ink) = match lamp {
            Some(lamp) if skin.lit_face => {
                let face = own_face.unwrap_or(lamp);
                (face, ink_on(face))
            }
            lamp => {
                let face = own_face.unwrap_or(brush.color(skin.face));
                (face, lamp.unwrap_or(brush.color(skin.ink)))
            }
        };
        let preset = brush.preset.icon.map_or(Glyph::None, Glyph::Icon);
        let glyph = picture.glyph.clone().unwrap_or(preset);
        Self {
            brush,
            skin,
            face,
            ink: picture.ink.map_or(ink, |ink| brush.color(ink)),
            glyph: brush.sign(glyph),
        }
    }

    /// Место для тени вокруг кнопки.
    fn extent(&self) -> Margins {
        let shadow = self.skin.shadow * self.brush.factor;
        if shadow <= 0.0 {
            return Margins::default();
        }
        let pixels = |share: f32| ((shadow * share).ceil() as u32).max(1);
        Margins {
            left: pixels(1.0),
            top: pixels(0.5),
            right: pixels(1.0),
            bottom: pixels(1.5) + 1,
        }
    }

    fn frame(&self, frame: Frame, extent: Margins) -> Result<RgbaImage, ArtError> {
        let (brush, skin) = (self.brush, self.skin);
        let (width, height) = (brush.width as f32, brush.height as f32);
        let face = match frame {
            Frame::Normal => self.face,
            Frame::Hover => lighten(self.face, skin.hover),
            Frame::Pressed => darken(self.face, skin.press),
        };
        let shade = skin.relief * SHADE;
        let (mut top, mut bottom) = (lighten(face, shade), darken(face, shade));
        if frame == Frame::Pressed {
            std::mem::swap(&mut top, &mut bottom);
        }

        let inset = brush.pixels(skin.inset);
        let (left, upper) = (extent.left as f32 + inset, extent.top as f32 + inset);
        let (inner_width, inner_height) = (width - inset * 2.0, height - inset * 2.0);
        let radius = (skin.radius * brush.factor).min(inner_width.min(inner_height) / 2.0);
        let border = brush.line(skin.border_width);
        let rect = Rect {
            left,
            top: upper,
            width: inner_width,
            height: inner_height,
            radius,
            flat: Flat {
                left: skin.flat_left,
                top: skin.flat_top,
                right: skin.flat_right,
                bottom: skin.flat_bottom,
            },
        };

        let mut content = String::new();
        if extent != Margins::default() {
            let blur = skin.shadow * brush.factor / 2.0;
            let shadow = rect.draw(0.0, &fill(fade(BLACK, SHADOW_OPACITY)));
            content.push_str(&format!(
                "<filter id=\"blur\" x=\"-1\" y=\"-1\" width=\"3\" height=\"3\">\
                 <feGaussianBlur stdDeviation=\"{blur}\"/></filter>\
                 <g filter=\"url(#blur)\" transform=\"translate(0 {blur})\">{shadow}</g>"
            ));
        }
        content.push_str(&gradient("face", (0.0, 1.0), &[(0.0, top), (1.0, bottom)]));
        content.push_str(&rect.draw(0.0, "fill=\"url(#face)\""));
        if skin.relief > 0.0 && frame != Frame::Pressed {
            // Блик лежит сразу под обводкой и гаснет к середине кнопки.
            let gloss = fade(WHITE, skin.relief * GLOSS);
            let stops = [(0.0, gloss), (0.4, fade(gloss, 0.0))];
            content.push_str(&gradient("gloss", (0.0, 1.0), &stops));
            let line = brush.line(1.0);
            let paint = format!("fill=\"none\" stroke=\"url(#gloss)\" stroke-width=\"{line}\"");
            content.push_str(&rect.draw(border + line / 2.0, &paint));
        }
        if border > 0.0 {
            let paint = stroke(brush.color(skin.border), border);
            content.push_str(&rect.draw(border / 2.0, &paint));
        }
        let center = (
            extent.left as f32 + width / 2.0,
            extent.top as f32 + height / 2.0,
        );
        let ink = match frame {
            Frame::Hover => lighten(self.ink, skin.hover),
            _ => self.ink,
        };
        content.push_str(&self.glyph(center, ink));
        let size = (
            width + (extent.left + extent.right) as f32,
            height + (extent.top + extent.bottom) as f32,
        );
        let mut image = self.brush.fonts.render(&document(size.0, size.1, &content));
        if let Glyph::File(file) = &self.glyph {
            self.stamp(&mut image, file, center, ink)?;
        }
        Ok(image)
    }

    fn glyph_side(&self) -> f32 {
        self.skin.glyph_size * self.brush.width.min(self.brush.height) as f32
    }

    fn glyph(&self, (x, y): (f32, f32), ink: Rgba) -> String {
        let side = self.glyph_side();
        match &self.glyph {
            Glyph::None | Glyph::File(_) => String::new(),
            Glyph::Icon(icon) => {
                let scale = side / GLYPH_SPAN;
                let half = icons::GRID / 2.0 * scale;
                let line = self.skin.stroke * self.brush.factor / scale;
                let (color, opacity) = (hex(ink), opacity(ink));
                format!(
                    "<g transform=\"translate({} {}) scale({scale})\" color=\"{color}\" \
                     opacity=\"{opacity}\" fill=\"none\" stroke=\"currentColor\" \
                     stroke-width=\"{line}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\
                     {}</g>",
                    x - half,
                    y - half,
                    icons::shape(*icon)
                )
            }
            Glyph::Text(text) => {
                let letters = text.chars().count().max(1) as f32;
                let widest = self.brush.width as f32 * TEXT_SPAN / (letters * LETTER_WIDTH);
                let size = (side / CAP_HEIGHT).min(widest);
                let baseline = y + size * CAP_HEIGHT / 2.0;
                format!(
                    "<text x=\"{x}\" y=\"{baseline}\" font-family=\"{}\" font-size=\"{size}\" \
                     font-weight=\"700\" text-anchor=\"middle\" {}>{}</text>",
                    escaped(self.brush.font),
                    fill(ink),
                    escaped(text)
                )
            }
        }
    }

    /// Рисунок из файла, перекрашенный в цвет знака.
    fn stamp(
        &self,
        image: &mut RgbaImage,
        file: &str,
        (x, y): (f32, f32),
        ink: Rgba,
    ) -> Result<(), ArtError> {
        let artwork = self.brush.open(file)?;
        let (width, height) = artwork.size();
        let scale = self.glyph_side() / width.max(height);
        let size = |length: f32| ((length * scale).round() as u32).max(1);
        let (width, height) = (size(width), size(height));
        let mut glyph = artwork.image(width, height);
        for pixel in glyph.pixels_mut() {
            pixel.0 = fade(ink, f32::from(pixel[3]) / 255.0);
        }
        let start = |center: f32, length: u32| (center - length as f32 / 2.0).round() as i64;
        imageops::overlay(image, &glyph, start(x, width), start(y, height));
        Ok(())
    }
}

/// Текст внутри разметки SVG.
fn escaped(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '"' => result.push_str("&quot;"),
            letter => result.push(letter),
        }
    }
    result
}
