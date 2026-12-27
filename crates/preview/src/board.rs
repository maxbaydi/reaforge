//! Раскладка панели: какие элементы видны, где стоят и чем закрашены.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use catalog::{Flag, Kind, Operator, Panel, Property};
use compiler::{Compiler, Mark};
use project::{MAX_FONTS, Problem, Project, Scale};
use theme_io::Color;
use walter::{Area, Coords, Env, Output, Program, place};

use crate::{digits, shown};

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
    /// Элементы, которые включены и без `lit`.
    pub on: &'static [&'static str],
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
            on: &[],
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
    /// Цвет, которым REAPER подкрасит рисунок вместе с тем, что под ним.
    pub dye: Option<Rgba>,
    pub text: TextLook,
    pub is_knob: bool,
    /// Надпись своего элемента.
    pub caption: Option<String>,
    /// Имя картинки кнопки или фона текста в показанном состоянии.
    pub image: Option<String>,
    /// Высота строки списка.
    pub row: Option<f32>,
    /// Цвет цифр на шкале индикатора: сверху и снизу. `None` — цифр не видно.
    pub scale: Option<[Rgba; 2]>,
    /// Списки, которые REAPER сам размещает внутри этой области.
    pub lists: Vec<Rows>,
    /// Цифры шкалы, которые тема ставит рядом с индикатором. В проекте таких
    /// элементов нет: их нельзя выбрать.
    pub marks: Vec<Piece>,
}

/// Список внутри области: эффекты или посылы полосы микшера.
#[derive(Clone, Debug, PartialEq)]
pub struct Rows {
    pub id: &'static str,
    /// Высота строки, если тема её задала.
    pub row: Option<f32>,
    /// Номер шрифта проекта, от 1.
    pub font: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextLook {
    /// Номер шрифта проекта, от 1. `None` — основной шрифт REAPER.
    pub font: Option<usize>,
    pub align: f32,
    /// Слева, сверху, справа, снизу.
    pub margins: [f32; 4],
}

#[derive(PartialEq)]
struct Layer {
    id: String,
    kind: Kind,
    caption: Option<String>,
    /// Картинка своей кнопки или рисунка.
    image: Option<String>,
    is_picture: bool,
    /// Цифры шкалы рядом с индикатором.
    marks: Vec<Layer>,
}

/// Собранная панель. Пересобирать нужно только при изменении проекта, макета
/// или масштаба; размер и состояние меняются на лету.
pub struct Board {
    panel: Panel,
    scale: Scale,
    program: Program,
    /// Текст, из которого собрана программа.
    source: String,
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
        let compiler = Compiler::new(project)?;
        let source = with_parameters(project, &compiler.panel(panel, layout, scale));
        let layers = layers(project, panel, &compiler.marks(panel));
        Ok(Self::build(panel, scale, source, layers))
    }

    fn build(panel: Panel, scale: Scale, source: String, layers: Vec<Layer>) -> Self {
        Self {
            panel,
            scale,
            program: Program::parse(&source),
            source,
            layers,
        }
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
        let shown = |layer: &Layer| {
            let coords = output.get(&catalog::name(self.panel, &layer.id, ""))?;
            let area = place(&coords, base, size);
            (!area.is_empty()).then(|| self.piece(layer, area, &output, state))
        };
        let with_marks = |layer: &Layer| {
            let mut piece = shown(layer)?;
            piece.marks = layer.marks.iter().filter_map(shown).collect();
            Some(piece)
        };
        self.layers.iter().filter_map(with_marks).collect()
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
        let background = color(Property::Background);
        let (fill, dye) = match layer.is_picture {
            true => (None, background.filter(|color| color[3] > 0)),
            false => (background, None),
        };
        Piece {
            id: layer.id.clone(),
            kind: layer.kind,
            area,
            ink,
            fill,
            dye,
            text,
            is_knob: layer.kind == Kind::Fader && is_knob(area, number(Property::Knob)),
            caption: layer.caption.clone(),
            image: match &layer.image {
                Some(own) => Some(own.clone()),
                None => shown::image(self.panel, &layer.id, area, state).map(str::to_owned),
            },
            row: number(Property::RowHeight).filter(|height| *height > 0.0),
            lists: match layer.kind {
                Kind::Area => self.lists(output),
                _ => Vec::new(),
            },
            scale: digits::inks(
                layer.kind,
                area,
                [Property::ScaleUnlitTop, Property::ScaleUnlitBottom].map(color),
            ),
            marks: Vec::new(),
        }
    }

    /// Списки без своего места: REAPER кладёт их в область полосы микшера.
    fn lists(&self, output: &Output) -> Vec<Rows> {
        let inner = catalog::elements(self.panel).filter(|known| known.kind == Kind::InnerList);
        let read = |id: &str, property: Property| {
            let slot = Kind::InnerList.slot(property)?;
            let coords = output.get(&catalog::name(self.panel, id, slot.attribute))?;
            Some(coords[slot.index]).filter(|value| *value > 0.0)
        };
        let lists = inner.map(|known| Rows {
            id: known.id,
            row: read(known.id, Property::RowHeight),
            font: read(known.id, Property::Font).map(|font| (font as usize - 1) % MAX_FONTS + 1),
        });
        lists.collect()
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

/// Раскладка панели вместе с параметрами темы, от которых она зависит.
fn with_parameters(project: &Project, source: &str) -> String {
    let mut program = String::new();
    for parameter in &project.parameters {
        let (id, default) = (&parameter.id, parameter.default);
        program.push_str(&format!("define_parameter {id} \"\" {default}\n"));
    }
    program.push_str(source);
    program
}

fn layers(project: &Project, panel: Panel, marks: &[Mark]) -> Vec<Layer> {
    let elements = project.panels.get(&panel).map(|design| &design.elements);
    let elements = elements.into_iter().flatten().rev();
    let layers = elements.filter_map(|element| {
        let kind = catalog::kind(panel, &element.id).filter(|kind| kind.is_placed())?;
        let own = marks.iter().filter(|mark| mark.meter == element.id);
        let mark = |mark: &Mark| Layer {
            id: mark.id.clone(),
            kind: Kind::Text,
            caption: Some(mark.text.clone()),
            image: None,
            is_picture: false,
            marks: Vec::new(),
        };
        Some(Layer {
            id: element.id.clone(),
            kind,
            caption: element.custom.as_ref().map(|custom| custom.text.clone()),
            image: element
                .image_format()
                .map(|_| catalog::custom_image(panel, &element.id)),
            is_picture: element.is_picture(),
            marks: own.map(mark).collect(),
        })
    });
    layers.collect()
}

/// Несколько собранных панелей. Копия стоит нескольких счётчиков; сравниваются
/// они по происхождению: пересобранная панель — уже другая.
#[derive(Clone, Default)]
pub struct Boards(BTreeMap<Panel, Rc<Board>>);

impl PartialEq for Boards {
    fn eq(&self, other: &Self) -> bool {
        let pairs = self.0.iter().zip(&other.0);
        let mut pairs = pairs.map(|((a, old), (b, new))| a == b && Rc::ptr_eq(old, new));
        self.0.len() == other.0.len() && pairs.all(|is_same| is_same)
    }
}

impl std::fmt::Debug for Boards {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        out.debug_set().entries(self.0.keys()).finish()
    }
}

impl Boards {
    /// Собирает панели проекта. Те, которых правка не коснулась, остаются
    /// прежними: перерисовывать их не нужно.
    pub fn renew<'a>(
        &self,
        project: &Project,
        panels: &[Panel],
        layout: impl Fn(Panel) -> Option<&'a str>,
        scale: Scale,
    ) -> Result<Self, Vec<Problem>> {
        let compiler = Compiler::new(project)?;
        let boards = panels.iter().map(|&panel| {
            let source = compiler.panel(panel, layout(panel), scale);
            let source = with_parameters(project, &source);
            let layers = layers(project, panel, &compiler.marks(panel));
            let known = self.0.get(&panel).filter(|known| {
                known.scale == scale && known.source == source && known.layers == layers
            });
            let board = known.cloned();
            let board =
                board.unwrap_or_else(|| Rc::new(Board::build(panel, scale, source, layers)));
            (panel, board)
        });
        Ok(Self(boards.collect()))
    }

    pub fn get(&self, panel: Panel) -> Option<&Rc<Board>> {
        self.0.get(&panel)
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
