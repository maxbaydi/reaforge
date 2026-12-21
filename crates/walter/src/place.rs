//! Привязка краёв элемента к размеру панели.

use crate::Coords;

/// Прямоугольник элемента на панели, в пикселях.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    /// Элемент без площади REAPER не показывает.
    pub fn is_empty(&self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }
}

/// Прямоугольник элемента на панели размера `panel`. `base` — размер, для
/// которого заданы координаты (`*.size`): на разницу между ними сдвигаются
/// края, каждый со своим множителем.
///
/// Округление повторяет REAPER 7.84 и сверено с его окном: место и размер
/// округляются отдельно, у сдвига отбрасывается дробная часть.
pub fn place(coords: &Coords, base: (f32, f32), panel: (f32, f32)) -> Area {
    let [x, y, width, height, left, top, right, bottom] = *coords;
    let (grown_x, grown_y) = (panel.0 - base.0, panel.1 - base.1);
    let (x, y) = (nearest(x), nearest(y));
    let shift = |factor: f32, grown: f32| (factor.clamp(0.0, 1.0) * grown).trunc();
    Area {
        left: x + shift(left, grown_x),
        top: y + shift(top, grown_y),
        right: x + nearest(width) + shift(right, grown_x),
        bottom: y + nearest(height) + shift(bottom, grown_y),
    }
}

/// Ближайшее целое, половина — вверх и для отрицательных чисел.
fn nearest(value: f32) -> f32 {
    (value + 0.5).floor()
}
