//! Шкала индикатора уровня: где на ней стоят децибелы.
//!
//! Места сняты со снимков REAPER 7.84 при его обычных настройках индикатора:
//! сверху +6 дБ, по высоте помещается 68 дБ, деления идут равномерно.

/// Децибелы у верхнего края индикатора.
pub const METER_TOP: f32 = 6.0;
/// Сколько децибел помещается по высоте индикатора.
pub const METER_RANGE: f32 = 68.0;
/// Строка RMS под шкалой мастера в микшере. От масштаба экрана не зависит.
pub const METER_RMS_ROW: f32 = 12.0;
/// Уровни, которые тема подписывает рядом с индикатором, сверху вниз.
pub const METER_LEVELS: [i32; 8] = [6, 0, -6, -12, -24, -36, -48, -60];

/// Через столько децибел стоят главные отметки: они остаются и на низком
/// индикаторе.
const MAIN_STEP: i32 = 12;
/// Ближе друг к другу цифры не ставятся, пикселей при 100 %.
const CLOSEST: f32 = 9.0;

/// Доля высоты индикатора от его верха до уровня.
pub fn level_share(level: f32) -> f32 {
    (METER_TOP - level) / METER_RANGE
}

/// Высота индикатора при 100 %, начиная с которой уровень подписан. Сначала
/// появляются главные отметки, потом остальные.
pub fn level_min_height(level: i32) -> f32 {
    let is_main = |level: &i32| level % MAIN_STEP == 0;
    let shown: Vec<i32> = match is_main(&level) {
        true => METER_LEVELS.into_iter().filter(is_main).collect(),
        false => METER_LEVELS.to_vec(),
    };
    let gaps = shown.windows(2).map(|pair| (pair[0] - pair[1]) as f32);
    let closest = gaps.fold(METER_RANGE, f32::min);
    (CLOSEST * METER_RANGE / closest).ceil()
}
