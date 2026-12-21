//! Раскладка панели: какие элементы видны, где стоят и чем закрашены.

use std::collections::{BTreeMap, BTreeSet};

use catalog::{Flag, Kind, Operator, Panel, Property};
use compiler::Compiler;
use project::{MAX_FONTS, Problem, Project, Scale};
use theme_io::Color;
use walter::{Area, Coords, Env, Output, Program, place};

use crate::shown;

/// Красный, зелёный, синий и непрозрачность.
pub type Rgba = [u8; 4];

/// Во сколько раз место может быть длиннее своей ширины, чтобы REAPER сам
/// выбрал ручку, а не фейдер.
const KNOB_ASPECT: f32 = 1.5;

/// Состояние, в котором показывается панель. Размер — в пикселях при 100 %.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub width: f32,
    pub height: f32,
    pub flags: BTreeSet<Flag>,
    /// Цвет трека; действует вместе с [`Flag::Colored`].
    pub track_color: Color,
    /// Значения параметров темы. Незаданные берутся по умолчанию.
    pub parameters: BTreeMap<String, i32>,
    /// Показать кнопки включёнными.
    pub lit: bool,
}

impl State {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            flags: BTreeSet::new(),
            track_color: Color::new(0, 0, 0),
            parameters: BTreeMap::new(),
            lit: false,
        }
    }
}

/// Элемент на панели. Координаты — в пикселях экрана выбранного масштаба.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub id: String,
    pub kind: Kind,
    pub area: Area,
    /// Основной цвет: текст или указатель. `None` — как решит REAPER.
    pub ink: Option<Rgba>,
    pub fill: Option<Rgba>,
    pub text: TextLook,
    pub is_knob: bool,
    /// Надпись своего элемента.
    pub caption: Option<String>,
    /// Имя картинки кнопки или фона текста в показанном состоянии.
    pub image: Option<String>,
    /// Высота строки списка.
    pub row: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextLook {
    /// Номер шрифта проекта, от 1. `None` — основной шрифт REAPER.
    pub font: Option<usize>,
    pub align: f32,
    /// Слева, сверху, справа, снизу.
    pub margins: [f32; 4],
}

struct Layer {
    id: String,
    kind: Kind,
    caption: Option<String>,
    /// Картинка своей кнопки.
    image: Option<String>,
}

/// Собранная панель. Пересобирать нужно только при изменении проекта, макета
/// или масштаба; размер и состояние меняются на лету.
pub struct Board {
    panel: Panel,
    scale: Scale,
    program: Program,
    /// Снизу вверх.
    layers: Vec<Layer>,
}

impl Board {
    pub fn new(
        project: &Project,
        panel: Panel,
        layout: Option<&str>,
        scale: Scale,
    ) -> Result<Self, Vec<Problem>> {
        let source = Compiler::new(project)?.panel(panel, layout, scale);
        let mut program = String::new();
        for parameter in &project.parameters {
            let (id, default) = (&parameter.id, parameter.default);
            program.push_str(&format!("define_parameter {id} \"\" {default}\n"));
        }
        program.push_str(&source);

        let elements = project.panels.get(&panel).map(|design| &design.elements);
        let layers = elements
            .into_iter()
            .flatten()
            .rev()
            .filter_map(|element| {
                let kind = catalog::kind(panel, &element.id).filter(|kind| kind.is_placed())?;
                Some(Layer {
                    id: element.id.clone(),
                    kind,
                    caption: element.custom.as_ref().map(|custom| custom.text.clone()),
                    image: element
                        .is_button()
                        .then(|| catalog::custom_image(panel, &element.id)),
                })
            })
            .collect();
        Ok(Self {
            panel,
            scale,
            program: Program::parse(&program),
            layers,
        })
    }

    pub fn panel(&self) -> Panel {
        self.panel
    }

    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// Размер, для которого заданы координаты, в пикселях при 100 %.
    pub fn base_size(&self, state: &State) -> (f32, f32) {
        let (width, height) = self.base(&self.evaluate(state), state);
        let factor = self.scale.factor();
        (width / factor, height / factor)
    }

    /// Видимые элементы снизу вверх.
    pub fn arrange(&self, state: &State) -> Vec<Piece> {
        let output = self.evaluate(state);
        let base = self.base(&output, state);
        let size = self.screen_size(state);
        self.layers
            .iter()
            .filter_map(|layer| {
                let coords = output.get(&catalog::name(self.panel, &layer.id, ""))?;
                let area = place(&coords, base, size);
                (!area.is_empty()).then(|| self.piece(layer, area, &output, state))
            })
            .collect()
    }

    fn piece(&self, layer: &Layer, area: Area, output: &Output, state: &State) -> Piece {
        let attribute = |property: Property| -> Option<(Coords, usize)> {
            let slot = layer.kind.slot(property)?;
            let name = catalog::name(self.panel, &layer.id, slot.attribute);
            Some((output.get(&name)?, slot.index))
        };
        let number = |property| attribute(property).map(|(coords, index)| coords[index]);
        let color = |property| {
            attribute(property).map(|(coords, index)| {
                let parts: Rgba = std::array::from_fn(|part| coords[index + part] as u8);
                parts
            })
        };
        // У фейдера на месте цвета текста — цвет указателя.
        let ink = color(Property::Color).or_else(|| color(Property::Pointer));
        let text = TextLook {
            font: number(Property::Font)
                .filter(|font| *font >= 1.0)
                .map(|font| (font as usize - 1) % MAX_FONTS + 1),
            align: number(Property::Align).unwrap_or(0.0),
            margins: [
                Property::MarginLeft,
                Property::MarginTop,
                Property::MarginRight,
                Property::MarginBottom,
            ]
            .map(|side| number(side).unwrap_or(0.0)),
        };
        Piece {
            id: layer.id.clone(),
            kind: layer.kind,
            area,
            ink,
            fill: color(Property::Background),
            text,
            is_knob: layer.kind == Kind::Fader && is_knob(area, number(Property::Knob)),
            caption: layer.caption.clone(),
            image: match &layer.image {
                Some(own) => Some(own.clone()),
                None => shown::image(self.panel, &layer.id, area, state).map(str::to_owned),
            },
            row: number(Property::RowHeight).filter(|height| *height > 0.0),
        }
    }

    fn evaluate(&self, state: &State) -> Output {
        let (width, height) = self.screen_size(state);
        let mut env = Env::reaper(width, height);
        for test in state.flags.iter().filter_map(|flag| flag.test(self.panel)) {
            let value = match test.operator {
                // Состояния в одной переменной складываются по битам.
                Operator::AnyBit => env.get(test.variable).unwrap_or(0.0) + test.enabled(),
                _ => test.enabled(),
            };
            env.set(test.variable, value);
        }
        if state.flags.contains(&Flag::Colored) {
            let Color { r, g, b } = state.track_color;
            for (name, part) in [("r", r), ("g", g), ("b", b)] {
                env.set(&format!("trackcolor_{name}"), f32::from(part));
            }
        }
        for (name, value) in &state.parameters {
            env.set(name, *value as f32);
        }
        self.program.evaluate(None, &env)
    }

    fn screen_size(&self, state: &State) -> (f32, f32) {
        let factor = self.scale.factor();
        (state.width * factor, state.height * factor)
    }

    fn base(&self, output: &Output, state: &State) -> (f32, f32) {
        let size = output.get(&catalog::name(self.panel, "", "size"));
        size.map_or(self.screen_size(state), |size| (size[0], size[1]))
    }
}

fn is_knob(area: Area, mode: Option<f32>) -> bool {
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    match mode.unwrap_or(0.0) {
        mode if mode > 0.0 => true,
        mode if mode < 0.0 => false,
        _ => width.max(height) < width.min(height) * KNOB_ASPECT,
    }
}
