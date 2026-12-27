//! Клип в аранжировке.
//!
//! Цвет клипа REAPER кладёт сам: прямоугольником, в цвет трека или темы. Картинка
//! ложится сверху, поэтому скруглённый угол — это уголок, закрашенный цветом
//! аранжировки, а середина прозрачна.

use catalog::Format;
use project::ItemSkin;
use theme_io::Margins;

use crate::brush::{ArtError, Brush};
use crate::paint::{BLACK, Flat, Rect, WHITE, document, fade, fill, gradient, stroke};
use crate::raster::render;
use crate::sprite::Sprite;

/// Непрозрачность света сверху и тени снизу при полном объёме.
const LIGHT: f32 = 0.35;
const SHADE: f32 = 0.45;
/// Середина, которую REAPER растягивает.
const STRETCHED: f32 = 4.0;
/// На какой высоте картинки виден весь переход от света к тени.
const HEIGHT: f32 = 48.0;

pub(crate) const SELECTED: &str = "selected";

pub(crate) fn draw(brush: &Brush, state: &str, under: project::Paint) -> Result<Sprite, ArtError> {
    if let Some(drawing) = &brush.picture.file {
        let artwork = brush.open(&drawing.normal)?;
        let (width, height) = artwork.size();
        let size = |side: f32| ((side * brush.factor).round() as u32).max(1);
        let image = artwork.image(size(width), size(height));
        return Ok(Sprite::plain(Format::Item, image));
    }
    let skin: ItemSkin = brush.skin();
    let gap = brush.pixels(skin.gap);
    let border = brush.line(skin.border_width);
    let radius = skin.radius * brush.factor;
    // Всё, что лежит у края, растягивать нельзя.
    let side = gap + radius.ceil().max(border).max(1.0);
    let width = side * 2.0 + STRETCHED;
    let height = (side * 2.0 + STRETCHED).max(brush.pixels(HEIGHT));
    let rect = Rect {
        left: gap,
        top: gap,
        width: width - gap * 2.0,
        height: height - gap * 2.0,
        radius,
        flat: Flat::default(),
    };

    let mut content = String::new();
    if state == SELECTED && skin.selected_light > 0.0 {
        // Волну REAPER рисует поверх: светлеет только сам клип.
        content.push_str(&rect.draw(0.0, &fill(fade(WHITE, skin.selected_light))));
    }
    if skin.relief > 0.0 {
        let stops = [
            (0.0, fade(WHITE, skin.relief * LIGHT)),
            (0.5, fade(WHITE, 0.0)),
        ];
        content.push_str(&gradient("light", (0.0, 1.0), &stops));
        content.push_str(&rect.draw(0.0, "fill=\"url(#light)\""));
        let stops = [
            (0.5, fade(BLACK, 0.0)),
            (1.0, fade(BLACK, skin.relief * SHADE)),
        ];
        content.push_str(&gradient("shade", (0.0, 1.0), &stops));
        content.push_str(&rect.draw(0.0, "fill=\"url(#shade)\""));
    }
    if gap > 0.0 || radius > 0.0 {
        content.push_str(&frame(width, height, &rect, &fill(brush.color(under))));
    }
    if border > 0.0 {
        let paint = match state {
            SELECTED => skin.selected,
            _ => skin.border,
        };
        content.push_str(&rect.draw(border / 2.0, &stroke(brush.color(paint), border)));
    }
    let side = side as u32;
    let margins = Margins {
        left: side,
        top: side,
        right: side,
        bottom: side,
    };
    let image = render(&document(width, height, &content));
    Ok(Sprite::stretched(Format::Item, image, margins))
}

/// Всё, что снаружи скруглённого места.
fn frame(width: f32, height: f32, rect: &Rect, paint: &str) -> String {
    let Rect {
        left,
        top,
        width: across,
        height: down,
        radius,
        ..
    } = *rect;
    let (flat, tall) = (across - radius * 2.0, down - radius * 2.0);
    let turn = |x: f32, y: f32| format!("a{radius} {radius} 0 0 1 {x} {y}");
    format!(
        "<path fill-rule=\"evenodd\" {paint} d=\"M0 0H{width}V{height}H0Z\
         M{} {top}h{flat}{}v{tall}{}h-{flat}{}v-{tall}{}Z\"/>",
        left + radius,
        turn(radius, radius),
        turn(-radius, radius),
        turn(-radius, -radius),
        turn(radius, -radius),
    )
}
