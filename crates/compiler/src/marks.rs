//! Цифры шкалы рядом с индикатором.
//!
//! REAPER пишет цифры только внутри индикатора, и узкому они не положены. Рядом
//! со шкалой их ставит тема: своими надписями, по одной на уровень. Место
//! надписи записано через место индикатора, поэтому цифры растягиваются вместе
//! с ним, а на низком индикаторе лишние прячутся.

use std::collections::BTreeMap;

use catalog::{
    CUSTOM_PREFIX, Kind, METER_LEVELS, METER_RMS_ROW, Panel, Property, level_min_height,
    level_share,
};
use project::{Custom, Design, Element, Project, Props, Rule, Style, Value};

use crate::cover::repeated;
use crate::text::number;

/// Начало имени надписи: за ним идут имя индикатора и номер уровня сверху.
const NAME: &str = "rf_mark";
/// Зазор между цифрами и индикатором.
const GAP: f32 = 2.0;
/// Ширина места под цифры, если тема её не задала.
const WIDTH: f32 = 16.0;
/// Размер букв, если шрифт цифр не задан: основной шрифт REAPER.
const USUAL_SIZE: f32 = 11.0;
/// Высота строки в размерах букв.
const LINE: f32 = 1.2;
/// Переменная с высотой индикатора на панели нынешнего размера.
pub(crate) const HEIGHT_VARIABLE: &str = "rf_mh";
/// Оформление индикатора, которое берут цифры.
const REPEATED: [Property; 2] = [Property::Color, Property::Font];

/// Надпись у шкалы: чей это уровень и где она стоит.
pub(crate) struct Place {
    pub meter: String,
    level: i32,
    /// Меньше нуля — слева от индикатора, больше — справа.
    side: f32,
    width: f32,
    /// Высота строки при 100 %.
    line: f32,
    /// Сколько пикселей внизу индикатора занято не шкалой.
    below: f32,
}

/// Цифра рядом с индикатором, как её увидит холст.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Имя надписи в раскладке.
    pub id: String,
    pub meter: String,
    pub text: String,
}

/// Добавляет панели надписи шкалы над каждым индикатором, который их просит.
pub(crate) fn marked(
    project: &Project,
    panel: Panel,
    design: &Design,
) -> (Design, BTreeMap<String, Place>) {
    let mut elements = Vec::with_capacity(design.elements.len());
    let mut places = BTreeMap::new();
    for element in &design.elements {
        let side = side(panel, element);
        for (index, level) in METER_LEVELS.into_iter().enumerate().filter(|_| side != 0.0) {
            let props = &element.style.props;
            let name = element.id.replace('.', "_");
            let id = format!("{CUSTOM_PREFIX}{NAME}_{name}_{index}");
            let place = Place {
                meter: element.id.clone(),
                level,
                side,
                width: number_of(props, Property::MarksWidth).unwrap_or(WIDTH),
                line: line(project, props),
                below: match catalog::kind(panel, &element.id) {
                    Some(Kind::MasterMixerMeter) => METER_RMS_ROW,
                    _ => 0.0,
                },
            };
            places.insert(id.clone(), place);
            let custom = Custom {
                text: level.to_string(),
                ..Custom::default()
            };
            elements.push(Element {
                id,
                custom: Some(custom),
                style: look(&element.style, side),
            });
        }
        elements.push(element.clone());
    }
    let design = Design {
        elements,
        ..design.clone()
    };
    (design, places)
}

/// Цифры панели по порядку: сверху вниз у каждого индикатора.
pub(crate) fn marks(project: &Project, panel: Panel, design: &Design) -> Vec<Mark> {
    let (marked, places) = marked(project, panel, design);
    let added = marked.elements.iter().filter_map(|element| {
        let place = places.get(&element.id)?;
        Some(Mark {
            id: element.id.clone(),
            meter: place.meter.clone(),
            text: place.level.to_string(),
        })
    });
    added.collect()
}

impl Place {
    /// Место надписи в командах WALTER. Привязка краёв считается от привязки
    /// индикатора `meter`: надпись стоит на той же доле его высоты.
    pub fn area(&self, meter: &str, factor: f32) -> String {
        let part = |index: usize| format!("{meter}{{{index}}}");
        let [x, y, width, height, left, top, right, bottom] = std::array::from_fn(part);
        let pixels = |value: f32| (value * factor).round();
        let (room, gap, line) = (pixels(self.width), pixels(GAP), self.line * factor);
        let (room, half) = (number(room), number(line / 2.0));
        let line = number(line);
        let start = match self.side < 0.0 {
            true => format!(
                "- [{x} {y} {room} {line} {left} {top} {left} {top}] [{} {half}]",
                number(pixels(self.width) + gap)
            ),
            false => format!(
                "+ - [{x} {y} {room} {line} {right} {top} {right} {top}] [{} {half}] [{width}]",
                number(-gap)
            ),
        };
        let share = number(level_share(self.level as f32));
        let below = number(self.below);
        let span =
            format!("- [0 {height} 0 0 0 {bottom} 0 {bottom}] [0 {below} 0 0 0 {top} 0 {top}]");
        format!("+ {start} * [0 {share} 0 0 0 {share} 0 {share}] {span}")
    }

    /// Проверка WALTER: индикатор ниже, чем нужно этой цифре.
    pub fn is_low(&self, factor: f32) -> String {
        let limit = number(level_min_height(self.level) * factor);
        format!("{HEIGHT_VARIABLE}{{0}}<{limit}")
    }
}

impl Place {
    /// Высота шкалы индикатора `meter` на панели нынешнего размера, в командах
    /// WALTER: по ней видно, каким цифрам хватает места. В раскладке записана
    /// высота при базовом размере панели `size`, а низ индикатора обычно
    /// следует за её краем.
    pub fn height(&self, size: &str, meter: &str) -> [String; 2] {
        let grown = format!("- [h] [{size}{{1}}]");
        let follows = format!("- [{meter}{{7}}] [{meter}{{5}}]");
        let whole = format!("+ [{meter}{{3}}] * [{HEIGHT_VARIABLE}{{0}}] {follows}");
        [grown, format!("- {whole} [{}]", number(self.below))]
    }
}

fn number_of(props: &Props, property: Property) -> Option<f32> {
    match props.get(&property) {
        Some(Value::Number(value)) => Some(*value),
        _ => None,
    }
}

/// С какой стороны индикатора стоят цифры. Ноль — их нет.
fn side(panel: Panel, element: &Element) -> f32 {
    let is_meter = catalog::kind(panel, &element.id).is_some_and(Kind::is_meter);
    let side = number_of(&element.style.props, Property::Marks).unwrap_or(0.0);
    if is_meter { side } else { 0.0 }
}

/// Высота строки цифр: чётная, чтобы середина попадала на пиксель.
fn line(project: &Project, props: &Props) -> f32 {
    let place = number_of(props, Property::Font).map(|font| font as usize);
    let font = place.and_then(|place| project.fonts.get(place.checked_sub(1)?));
    let size = font.map_or(USUAL_SIZE, |font| f32::from(font.size));
    (size * LINE / 2.0).ceil() * 2.0
}

/// Цвет и шрифт индикатора вместе с правилами; цифры прижаты к нему. Правило,
/// которое убирает цифры, прячет надпись; сторону правила не меняют.
fn look(meter: &Style, side: f32) -> Style {
    let mut style = repeated(meter, &REPEATED);
    let align = if side < 0.0 { 1.0 } else { 0.0 };
    style.props.insert(Property::Align, Value::Number(align));
    let hides = |rule: &Rule| {
        let is_shown = number_of(&rule.set, Property::Marks)? != 0.0;
        Some(Rule {
            when: rule.when.clone(),
            set: Props::from([(Property::Visible, Value::Flag(is_shown))]),
        })
    };
    style.rules.extend(meter.rules.iter().filter_map(hides));
    style
}
