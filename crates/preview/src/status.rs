//! Время в транспорте.
//!
//! REAPER берёт из темы только название шрифта. Пишет он время жирным и такого
//! размера, чтобы надпись вошла в своё поле и по высоте, и по ширине; состояние
//! стоит у правого края буквами поменьше. Замерено на REAPER 7.84.

/// Какую долю высоты поля занимает строка времени.
const BY_HEIGHT: f32 = 0.68;
/// Во сколько раз поле шире одной буквы времени.
const BY_WIDTH: f32 = 16.2;
/// Буквы состояния относительно букв времени.
pub(crate) const STATE_SHARE: f32 = 0.7;

/// Размер букв времени в поле такого размера.
pub(crate) fn time_size(width: f32, height: f32) -> f32 {
    (height * BY_HEIGHT).min(width / BY_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::time_size;

    #[test]
    fn the_time_fits_its_field() {
        // Поле шириной 320: размер растёт с высотой, пока надпись входит.
        let seen = [(14.0, 9.0), (20.0, 13.6), (24.0, 16.3), (28.0, 19.0)];
        for (height, size) in seen {
            let found = time_size(320.0, height);
            assert!((found - size).abs() < 1.0, "высота {height}: {found}");
        }
        for height in [32.0, 40.0, 64.0] {
            assert!((time_size(320.0, height) - 20.0).abs() < 1.0);
        }
        // В узком поле буквы мельче при той же высоте.
        assert!((time_size(220.0, 32.0) - 13.6).abs() < 1.0);
    }
}
