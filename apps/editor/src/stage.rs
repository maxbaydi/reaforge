//! Что показано на холсте: панель, её размер, макет и состояние.

use std::collections::BTreeMap;

use catalog::{Flag, Panel, Property};
use preview::{Gallery, State};
use project::{Condition, Project, Scale, Style, Value};
use theme_io::Color;

/// Цвет трека, с которого начинается показ.
const SAMPLE_COLOR: Color = Color::new(0x3f, 0x8f, 0xc9);

/// Увеличения, между которыми переключаются кнопки и клавиши.
pub const ZOOMS: [u8; 5] = [1, 2, 3, 4, 6];

/// Пределы размеров панели для ползунков, в пикселях при 100 %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// `None` — ширину задаёт сама тема.
    pub width: Option<(f32, f32)>,
    pub height: (f32, f32),
}

/// Что открыто на холсте.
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
    pub page: Page,
    /// Показанная панель, а на других страницах — последняя из показанных.
    pub panel: Panel,
    pub layout: Option<String>,
    pub scale: Scale,
    /// Во сколько раз панель увеличена на экране.
    pub zoom: u8,
    /// У каждой панели свои размеры и состояние: они сохраняются, пока
    /// пользователь переключается между панелями.
    states: BTreeMap<Panel, State>,
}

impl Stage {
    pub fn new(project: &Project) -> Self {
        let states = Panel::ALL.map(|panel| {
            let props = project.panels.get(&panel).map(|design| &design.style.props);
            let side = |side: Property| match props.and_then(|props| props.get(&side)) {
                Some(Value::Number(length)) => *length,
                _ => 0.0,
            };
            let mut state = State::new(side(Property::Width), side(Property::Height));
            state.track_color = SAMPLE_COLOR;
            (panel, state)
        });
        Self {
            page: Page::Panel,
            panel: Panel::Track,
            layout: None,
            scale: Scale::Normal,
            zoom: ZOOMS[1],
            states: BTreeMap::from(states),
        }
    }

    pub fn state(&self) -> &State {
        &self.states[&self.panel]
    }

    pub fn state_mut(&mut self) -> &mut State {
        self.states
            .entry(self.panel)
            .or_insert(State::new(0.0, 0.0))
    }

    /// Переходит к другой панели. Макеты у панелей разные, поэтому выбранный
    /// сбрасывается.
    pub fn show(&mut self, panel: Panel) {
        self.page = Page::Panel;
        if self.panel != panel {
            self.panel = panel;
            self.layout = None;
        }
    }

    /// Меняет размер панели на холсте, не выходя за пределы.
    pub fn resize(&mut self, width: f32, height: f32) {
        let limits = self.limits();
        let state = self.state_mut();
        if let Some((min, max)) = limits.width {
            state.width = width.clamp(min, max);
        }
        state.height = height.clamp(limits.height.0, limits.height.1);
    }

    /// Следующее увеличение: больше или меньше нынешнего.
    pub fn zoom_step(&mut self, bigger: bool) {
        let next = match bigger {
            true => ZOOMS.iter().find(|zoom| **zoom > self.zoom),
            false => ZOOMS.iter().rev().find(|zoom| **zoom < self.zoom),
        };
        self.zoom = next.copied().unwrap_or(self.zoom);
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
