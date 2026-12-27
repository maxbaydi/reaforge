//! Настройки вида самого REAPER.
//!
//! Тема их задать не может: они лежат в настройках REAPER и в его действиях.
//! Редактор меняет их скриптом вместе с темой. Каждое значение проверено на
//! окне REAPER 7.84; имена настроек — из `reaper.ini`, номера действий — из
//! списка действий REAPER.

use serde::{Deserialize, Serialize};

/// «Grid line Z order» в настройках вида.
const GRID_ORDER: &str = "gridinbg";
/// Кнопки и ручка громкости на клипах: набор флажков «Media item buttons».
const ITEM_BUTTONS: &str = "itemicons";
/// Набор кнопок, который REAPER показывает после установки.
const USUAL_ITEM_BUTTONS: &str = "16765";
/// «Dotted grid lines»: 1 — пунктир, 0 — сплошные линии.
const GRID_DOTS: &str = "griddot";
/// Деление сетки открытого проекта в четвертях: 1 — четверть, 0.0625 — 1/64.
const GRID_DIVISION: &str = "projgriddiv";
/// Наименьшее расстояние между линиями сетки в пикселях: линии чаще REAPER
/// прячет, поэтому мелкая сетка редеет и густеет вместе с масштабом.
const GRID_SPACING: &str = "projgridmin";
/// То же для привязки: она следует за видимыми линиями.
const SNAP_SPACING: &str = "projgridsnapmin";
/// Transport: Show transport docked below arrange и соседние действия: включено
/// всегда одно.
const TRANSPORT_BELOW: u32 = 41603;
const TRANSPORT_ABOVE_RULER: u32 = 41604;
const TRANSPORT_BOTTOM: u32 = 41605;
const TRANSPORT_TOP: u32 = 41606;
/// Transport: Show transport in docker.
const TRANSPORT_IN_DOCKER: u32 = 41608;
const TRANSPORT_PLACES: [u32; 5] = [
    TRANSPORT_BELOW,
    TRANSPORT_ABOVE_RULER,
    TRANSPORT_BOTTOM,
    TRANSPORT_TOP,
    TRANSPORT_IN_DOCKER,
];
/// View: Time unit for ruler: Measures.Beats.
const RULER_BARS: u32 = 40367;
/// View: Time unit for ruler: Measures.Beats (minimal).
const RULER_BARS_MINIMAL: u32 = 41916;
/// View: Time unit for ruler: Minutes:Seconds.
const RULER_TIME: u32 = 40365;
/// Все единицы линейки: включена всегда одна.
const RULER_UNITS: [u32; 9] = [
    RULER_TIME,
    RULER_BARS,
    40368,
    40369,
    40370,
    RULER_BARS_MINIMAL,
    41973,
    43204,
    43205,
];
/// View: Secondary time unit for ruler: None.
const SECOND_NONE: u32 = 42360;
/// View: Secondary time unit for ruler: Minutes:Seconds.
const SECOND_TIME: u32 = 42361;
const SECOND_UNITS: [u32; 7] = [SECOND_NONE, SECOND_TIME, 42362, 42363, 42364, 42365, 43705];
/// Options: Toggle grid lines.
const GRID_LINES: u32 = 40145;
/// View: Toggle show/hide item labels.
const ITEM_LABELS: u32 = 40651;
/// View: Toggle displaying labels above/within media items.
const LABELS_ABOVE: u32 = 40258;
/// Peaks: Rectify peaks.
const RECTIFY_PEAKS: u32 = 42307;
/// View: Show TCP on right side of arrange.
const TRACKS_ON_RIGHT: u32 = 42373;
/// Mixer: Toggle show master track on right side.
const MASTER_ON_RIGHT: u32 = 40389;
/// Mixer: Toggle show FX inserts (when size permits).
const MIXER_EFFECTS: u32 = 40549;
/// Mixer: Toggle show sends (when size permits).
const MIXER_SENDS: u32 = 40557;

/// Что скрипт меняет в REAPER.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Настройка из `reaper.ini`: имя и значение.
    Variable(&'static str, &'static str),
    /// Действие-переключатель по номеру: каким ему быть.
    Toggle(u32, bool),
    /// Одно действие из группы, в которой включено всегда одно: само действие и
    /// вся группа. По группе REAPER сообщает, что было выбрано прежде.
    Pick(u32, &'static [u32]),
}

/// Одно из значений настройки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewChoice {
    /// Имя в файле проекта.
    pub id: &'static str,
    pub changes: &'static [Change],
}

/// Настройка вида REAPER, которую тема может попросить включить.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum View {
    /// Линии сетки поверх клипов или под ними.
    GridOrder,
    GridLines,
    /// Название клипа: над ним, внутри или скрыто.
    ClipName,
    /// Кнопки и ручка громкости на клипах.
    ClipButtons,
    /// Волна: обычная или выпрямленная.
    Peaks,
    /// С какой стороны от клипов панели треков.
    TracksSide,
    /// С какой стороны микшера мастер.
    MixerMaster,
    /// Список эффектов в полосе микшера.
    MixerEffects,
    /// Список посылов в полосе микшера.
    MixerSends,
    /// Линии сетки: пунктир или сплошные.
    GridStyle,
    /// Сетка постоянная или следует за масштабом.
    GridDensity,
    /// Где стоит транспорт.
    TransportPlace,
    /// Единицы линейки времени.
    RulerUnit,
    /// Вторая шкала на линейке.
    RulerSecond,
}

const fn choice(id: &'static str, changes: &'static [Change]) -> ViewChoice {
    ViewChoice { id, changes }
}

/// Показать или скрыть одним переключателем.
const fn shown_or_hidden(shown: &'static [Change], hidden: &'static [Change]) -> [ViewChoice; 2] {
    [choice("shown", shown), choice("hidden", hidden)]
}

const fn sides(left: &'static [Change], right: &'static [Change]) -> [ViewChoice; 2] {
    [choice("left", left), choice("right", right)]
}

const GRID_ORDERS: [ViewChoice; 2] = [
    choice("over", &[Change::Variable(GRID_ORDER, "1")]),
    choice("under", &[Change::Variable(GRID_ORDER, "2")]),
];
const GRID_LINE_CHOICES: [ViewChoice; 2] = shown_or_hidden(
    &[Change::Toggle(GRID_LINES, true)],
    &[Change::Toggle(GRID_LINES, false)],
);
// Скрытое название REAPER оставляет над клипом: так у всех значений одни и те
// же переключатели, и любое из них можно вернуть.
const CLIP_NAMES: [ViewChoice; 3] = [
    choice(
        "above",
        &[
            Change::Toggle(ITEM_LABELS, true),
            Change::Toggle(LABELS_ABOVE, true),
        ],
    ),
    choice(
        "inside",
        &[
            Change::Toggle(ITEM_LABELS, true),
            Change::Toggle(LABELS_ABOVE, false),
        ],
    ),
    choice(
        "hidden",
        &[
            Change::Toggle(ITEM_LABELS, false),
            Change::Toggle(LABELS_ABOVE, true),
        ],
    ),
];
const CLIP_BUTTONS: [ViewChoice; 2] = shown_or_hidden(
    &[Change::Variable(ITEM_BUTTONS, USUAL_ITEM_BUTTONS)],
    &[Change::Variable(ITEM_BUTTONS, "0")],
);
const PEAKS: [ViewChoice; 2] = [
    choice("normal", &[Change::Toggle(RECTIFY_PEAKS, false)]),
    choice("rectified", &[Change::Toggle(RECTIFY_PEAKS, true)]),
];
const TRACKS_SIDES: [ViewChoice; 2] = sides(
    &[Change::Toggle(TRACKS_ON_RIGHT, false)],
    &[Change::Toggle(TRACKS_ON_RIGHT, true)],
);
const MIXER_MASTERS: [ViewChoice; 2] = sides(
    &[Change::Toggle(MASTER_ON_RIGHT, false)],
    &[Change::Toggle(MASTER_ON_RIGHT, true)],
);
const MIXER_EFFECT_CHOICES: [ViewChoice; 2] = shown_or_hidden(
    &[Change::Toggle(MIXER_EFFECTS, true)],
    &[Change::Toggle(MIXER_EFFECTS, false)],
);
const MIXER_SEND_CHOICES: [ViewChoice; 2] = shown_or_hidden(
    &[Change::Toggle(MIXER_SENDS, true)],
    &[Change::Toggle(MIXER_SENDS, false)],
);

const GRID_STYLES: [ViewChoice; 2] = [
    choice("dotted", &[Change::Variable(GRID_DOTS, "1")]),
    choice("solid", &[Change::Variable(GRID_DOTS, "0")]),
];
const GRID_DENSITIES: [ViewChoice; 2] = [
    choice(
        "fixed",
        &[
            Change::Variable(GRID_DIVISION, "1"),
            Change::Variable(GRID_SPACING, "8"),
            Change::Variable(SNAP_SPACING, "8"),
        ],
    ),
    choice(
        "adaptive",
        &[
            Change::Variable(GRID_DIVISION, "0.0625"),
            Change::Variable(GRID_SPACING, "20"),
            Change::Variable(SNAP_SPACING, "20"),
        ],
    ),
];
const TRANSPORT_PLACE_CHOICES: [ViewChoice; 4] = [
    choice("below", &[Change::Pick(TRANSPORT_BELOW, &TRANSPORT_PLACES)]),
    choice(
        "above-ruler",
        &[Change::Pick(TRANSPORT_ABOVE_RULER, &TRANSPORT_PLACES)],
    ),
    choice(
        "bottom",
        &[Change::Pick(TRANSPORT_BOTTOM, &TRANSPORT_PLACES)],
    ),
    choice("top", &[Change::Pick(TRANSPORT_TOP, &TRANSPORT_PLACES)]),
];
const RULER_UNIT_CHOICES: [ViewChoice; 3] = [
    choice("bars", &[Change::Pick(RULER_BARS, &RULER_UNITS)]),
    choice(
        "bars-minimal",
        &[Change::Pick(RULER_BARS_MINIMAL, &RULER_UNITS)],
    ),
    choice("time", &[Change::Pick(RULER_TIME, &RULER_UNITS)]),
];
const RULER_SECOND_CHOICES: [ViewChoice; 2] = [
    choice("time", &[Change::Pick(SECOND_TIME, &SECOND_UNITS)]),
    choice("none", &[Change::Pick(SECOND_NONE, &SECOND_UNITS)]),
];

impl View {
    pub const ALL: [Self; 14] = [
        Self::ClipName,
        Self::ClipButtons,
        Self::Peaks,
        Self::GridOrder,
        Self::GridLines,
        Self::GridStyle,
        Self::GridDensity,
        Self::RulerUnit,
        Self::RulerSecond,
        Self::TransportPlace,
        Self::TracksSide,
        Self::MixerMaster,
        Self::MixerEffects,
        Self::MixerSends,
    ];

    /// Значения настройки. Первое — то, что в REAPER сразу после установки.
    pub fn choices(self) -> &'static [ViewChoice] {
        match self {
            Self::GridOrder => &GRID_ORDERS,
            Self::GridLines => &GRID_LINE_CHOICES,
            Self::ClipName => &CLIP_NAMES,
            Self::ClipButtons => &CLIP_BUTTONS,
            Self::Peaks => &PEAKS,
            Self::TracksSide => &TRACKS_SIDES,
            Self::MixerMaster => &MIXER_MASTERS,
            Self::MixerEffects => &MIXER_EFFECT_CHOICES,
            Self::MixerSends => &MIXER_SEND_CHOICES,
            Self::GridStyle => &GRID_STYLES,
            Self::GridDensity => &GRID_DENSITIES,
            Self::TransportPlace => &TRANSPORT_PLACE_CHOICES,
            Self::RulerUnit => &RULER_UNIT_CHOICES,
            Self::RulerSecond => &RULER_SECOND_CHOICES,
        }
    }

    /// Значение с этим именем.
    pub fn choice(self, id: &str) -> Option<&'static ViewChoice> {
        self.choices().iter().find(|choice| choice.id == id)
    }
}
