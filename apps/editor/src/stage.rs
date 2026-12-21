//! Что показано на холсте: всё окно REAPER или одна панель, её размер, макет и
//! состояние.

use std::collections::BTreeMap;

use catalog::{Flag, Panel, Property};
use preview::{Gallery, State, Who};
use project::{Condition, Project, Scale, Style, Value};
use theme_io::Color;

/// Цвет трека, с которого начинается показ.
const SAMPLE_COLOR: Color = Color::new(0x3f, 0x8f, 0xc9);

/// Увеличения, между которыми переключаются кнопки и клавиши.
pub const ZOOMS: [u8; 5] = [1, 2, 3, 4, 6];

/// Уже этого общий холст не сжимается, в пикселях темы: дальше он прокручивается.
const MIN_ROOM: f32 = 760.0;
/// Место для холста, пока окно его не измерило, в точках экрана.
const USUAL_ROOM: f32 = 900.0;

/// Панели одной колонки: ширина в REAPER у них общая.
const COLUMN: [Panel; 3] = [Panel::Track, Panel::MasterTrack, Panel::Envelope];
/// Полосы микшера: у них общая высота.
const STRIPS: [Panel; 2] = [Panel::Mixer, Panel::MasterMixer];

/// Трек на общем холсте. Их там несколько, и каждый в своём состоянии: так видно,
/// как тема выглядит в работе.
struct Example {
    who: Who,
    flags: &'static [Flag],
    /// Включённые кнопки.
    on: &'static [&'static str],
    color: Option<Color>,
}

/// Первый — обычный трек без особых состояний.
const EXAMPLES: [Example; 3] = [
    Example {
        who: Who {
            name: "Drums",
            number: "1",
        },
        flags: &[],
        on: &[],
        color: None,
    },
    Example {
        who: Who {
            name: "Bass",
            number: "2",
        },
        flags: &[Flag::Colored, Flag::HasEffects],
        on: &["solo"],
        color: Some(Color::new(0x4f, 0xa3, 0x6b)),
    },
    Example {
        who: Who {
            name: "Vocals",
            number: "3",
        },
        flags: &[Flag::Selected, Flag::Armed, Flag::HasEffects],
        on: &[],
        color: None,
    },
];
/// Сколько треков на общем холсте.
pub const TRACKS: usize = EXAMPLES.len();

/// Пределы размеров панели для ползунков, в пикселях при 100 %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// `None` — ширину задаёт сама тема.
    pub width: Option<(f32, f32)>,
    pub height: (f32, f32),
}

/// Что открыто для правки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Panel,
    /// Кнопки тулбаров, клипов и таблиц.
    Buttons,
    /// Цвета окон REAPER.
    Colors,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    /// На холсте всё окно REAPER сразу, а не одна страница.
    pub whole: bool,
    pub page: Page,
    /// Показанная панель, а на других страницах — последняя из показанных.
    pub panel: Panel,
    /// Который из одинаковых треков общего холста выбран.
    pub example: usize,
    pub layout: Option<String>,
    pub scale: Scale,
    /// Во сколько раз увеличены отдельная панель и всё окно.
    zoom: u8,
    whole_zoom: u8,
    /// Названия клипов внутри клипа, а не над ним: это выбирают в самом REAPER.
    pub names_inside: bool,
    /// Ширина, которую окно программы отводит холсту, в точках экрана.
    pub room: f32,
    /// У каждой панели свои размеры и состояние: они сохраняются, пока
    /// пользователь переключается между панелями.
    states: BTreeMap<Panel, State>,
}

impl Stage {
    pub fn new(project: &Project) -> Self {
        let mut states = BTreeMap::from(Panel::ALL.map(|panel| {
            let props = project.panels.get(&panel).map(|design| &design.style.props);
            let side = |side: Property| match props.and_then(|props| props.get(&side)) {
                Some(Value::Number(length)) => *length,
                _ => 0.0,
            };
            let mut state = State::new(side(Property::Width), side(Property::Height));
            state.track_color = SAMPLE_COLOR;
            (panel, state)
        }));
        let (width, height) = (states[&Panel::Track].width, states[&Panel::Mixer].height);
        for (panel, state) in &mut states {
            if COLUMN.contains(panel) {
                state.width = width;
            }
            if STRIPS.contains(panel) {
                state.height = height;
            }
        }
        Self {
            whole: true,
            page: Page::Panel,
            panel: Panel::Track,
            example: 0,
            layout: None,
            scale: Scale::Normal,
            zoom: ZOOMS[1],
            whole_zoom: ZOOMS[0],
            names_inside: false,
            room: USUAL_ROOM,
            states,
        }
    }

    /// Новая сцена для другого проекта: холст остаётся таким, каким был.
    pub fn restart(&self, project: &Project) -> Self {
        Self {
            whole: self.whole,
            zoom: self.zoom,
            whole_zoom: self.whole_zoom,
            names_inside: self.names_inside,
            room: self.room,
            ..Self::new(project)
        }
    }

    /// Состояние панели, заданное пользователем.
    pub fn settings(&self) -> &State {
        &self.states[&self.panel]
    }

    /// Состояние, в котором панель видна на холсте.
    pub fn state_of(&self, panel: Panel, example: usize) -> State {
        let mut state = self.states[&panel].clone();
        if !self.whole {
            return state;
        }
        if panel == Panel::Transport {
            // Транспорт занимает всю ширину окна.
            state.width = (self.width() / self.magnification()).floor();
        }
        if let Some(example) = example_of(panel, example) {
            state.flags.extend(example.flags);
            state.on = example.on;
            state.track_color = example.color.unwrap_or(state.track_color);
        }
        state
    }

    /// Имя и номер трека на панели.
    pub fn who(&self, panel: Panel, example: usize) -> Who {
        let example = example_of(panel, example).filter(|_| self.whole);
        example.map(|example| example.who).unwrap_or_default()
    }

    /// Цвет, который трек-пример даёт своим клипам.
    pub fn clip_color(&self, example: usize) -> Option<Color> {
        let state = self.state_of(Panel::Track, example);
        let is_colored = state.flags.contains(&Flag::Colored);
        is_colored.then_some(state.track_color)
    }

    pub fn is_open(&self, panel: Panel, example: usize) -> bool {
        (self.page, self.panel, self.example) == (Page::Panel, panel, example)
    }

    pub fn zoom(&self) -> u8 {
        if self.whole {
            self.whole_zoom
        } else {
            self.zoom
        }
    }

    pub fn set_zoom(&mut self, zoom: u8) {
        if self.whole {
            self.whole_zoom = zoom;
        } else {
            self.zoom = zoom;
        }
    }

    /// Сколько точек экрана занимает пиксель темы.
    pub fn magnification(&self) -> f32 {
        f32::from(self.zoom()) * self.scale.factor()
    }

    /// Ширина общего холста, в точках экрана.
    pub fn width(&self) -> f32 {
        self.room.max(MIN_ROOM * self.magnification())
    }

    /// Ширину этой панели задаёт окно, и менять её незачем.
    pub fn is_fluid(&self) -> bool {
        self.whole && self.panel == Panel::Transport
    }

    pub fn state_mut(&mut self) -> &mut State {
        self.states
            .entry(self.panel)
            .or_insert(State::new(0.0, 0.0))
    }

    /// Переходит к другой панели. Макеты у панелей разные, поэтому выбранный
    /// сбрасывается.
    pub fn open(&mut self, panel: Panel, example: usize) {
        self.page = Page::Panel;
        self.example = example;
        if self.panel != panel {
            self.panel = panel;
            self.layout = None;
        }
    }

    /// Меняет размер панели на холсте, не выходя за пределы. Общая сторона
    /// меняется и у соседних панелей.
    pub fn resize(&mut self, width: f32, height: f32) {
        let limits = self.limits();
        let shares = |panels: &[Panel], panel: &Panel| {
            *panel == self.panel || panels.contains(panel) && panels.contains(&self.panel)
        };
        for (panel, state) in &mut self.states {
            if let Some((min, max)) = limits.width.filter(|_| shares(&COLUMN, panel)) {
                state.width = width.clamp(min, max);
            }
            if shares(&STRIPS, panel) {
                state.height = height.clamp(limits.height.0, limits.height.1);
            }
        }
    }

    /// Следующее увеличение: больше или меньше нынешнего.
    pub fn zoom_step(&mut self, bigger: bool) {
        let current = self.zoom();
        let next = match bigger {
            true => ZOOMS.iter().find(|zoom| **zoom > current),
            false => ZOOMS.iter().rev().find(|zoom| **zoom < current),
        };
        self.set_zoom(next.copied().unwrap_or(current));
    }

    pub fn toggle(&mut self, flag: Flag) {
        let flags = &mut self.state_mut().flags;
        if !flags.remove(&flag) {
            flags.insert(flag);
        }
    }

    pub fn limits(&self) -> Limits {
        match self.panel {
            Panel::Track | Panel::MasterTrack | Panel::Envelope => Limits {
                width: Some((80.0, 700.0)),
                height: (4.0, 240.0),
            },
            Panel::Mixer | Panel::MasterMixer => Limits {
                width: None,
                height: (100.0, 900.0),
            },
            Panel::Transport => Limits {
                width: Some((200.0, 1900.0)),
                height: (24.0, 120.0),
            },
        }
    }
}

/// Мастер, огибающие и транспорт на холсте в одном экземпляре.
fn example_of(panel: Panel, example: usize) -> Option<&'static Example> {
    let is_track = matches!(panel, Panel::Track | Panel::Mixer);
    EXAMPLES.get(example).filter(|_| is_track)
}

/// Состояния, от которых зависит вид панели: остальные переключать незачем.
pub fn used_flags(project: &Project, panel: Panel) -> Vec<Flag> {
    let mut used = Vec::new();
    each_condition(project, panel, |condition| {
        if let Condition::Flag(flag, _) = condition {
            used.push(*flag);
        }
    });
    let elements = project.panels.get(&panel).map(|design| &design.elements);
    let ids = elements.into_iter().flatten().map(|element| &*element.id);
    // Пустое имя — фон самой панели.
    for id in ids.chain([""]) {
        used.extend(Gallery::flags(panel, id));
    }
    Flag::ALL
        .into_iter()
        .filter(|flag| used.contains(flag))
        .collect()
}

/// Параметры темы, от которых зависит вид панели.
pub fn used_parameters(project: &Project, panel: Panel) -> Vec<project::Parameter> {
    let mut used: Vec<String> = Vec::new();
    each_condition(project, panel, |condition| {
        if let Condition::Parameter(id, ..) = condition {
            used.push(id.clone());
        }
    });
    let parameters = project.parameters.iter();
    parameters
        .filter(|parameter| used.contains(&parameter.id))
        .cloned()
        .collect()
}

fn each_condition(project: &Project, panel: Panel, mut visit: impl FnMut(&Condition)) {
    let Some(design) = project.panels.get(&panel) else {
        return;
    };
    let elements = design.elements.iter().map(|element| &element.style);
    let groups = design.groups.iter().map(|group| &group.style);
    let styles: Vec<&Style> = std::iter::once(&design.style)
        .chain(elements)
        .chain(groups)
        .collect();
    for rule in styles.iter().flat_map(|style| &style.rules) {
        rule.when.iter().for_each(&mut visit);
    }
}
