//! Цифры на шкале индикатора.
//!
//! Выключателя у темы нет: цифры прячет прозрачный цвет.

use catalog::Property;
use project::{Design, Paint, Value};
use theme_io::Color;

use crate::style::{forget, style, style_mut};

/// Чем рисуются цифры: пик, RMS и сама шкала.
const INKS: [Property; 6] = [
    Property::Readout,
    Property::RmsReadout,
    Property::ScaleLitTop,
    Property::ScaleLitBottom,
    Property::ScaleUnlitTop,
    Property::ScaleUnlitBottom,
];
/// Цвета, которые без цифр не нужны: перегрузка и тени.
const SHADES: [Property; 5] = [
    Property::ReadoutClip,
    Property::ScaleLitTopShadow,
    Property::ScaleLitBottomShadow,
    Property::ScaleUnlitTopShadow,
    Property::ScaleUnlitBottomShadow,
];
const CLEAR: Value = Value::Paint(Paint::Fixed {
    color: Color::new(0, 0, 0),
    alpha: 0,
});

/// Индикатор на панели один, и зовут его везде одинаково.
const METER: &str = "meter";

/// Показаны ли цифры на индикаторе панели. Хватает ли им места — решает REAPER.
/// `None` — индикатора на панели нет.
pub fn scale_shown(design: &Design) -> Option<bool> {
    let style = style(design, METER)?;
    let is_clear = |ink: &Property| style.props.get(ink) == Some(&CLEAR);
    Some(!INKS.iter().all(is_clear))
}

/// Прячет цифры или возвращает их такими, какими их рисует сам REAPER.
pub fn set_scale(design: &mut Design, shown: bool) {
    let Some(style) = style_mut(design, METER) else {
        return;
    };
    // Правило с цветом шкалы вернуло бы спрятанное.
    forget(style, &INKS);
    forget(style, &SHADES);
    if !shown {
        style.props.extend(INKS.map(|ink| (ink, CLEAR)));
    }
}
