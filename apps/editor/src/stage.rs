//! Что показано на холсте: всё окно REAPER или одна панель, её размер, макет и
//! состояние.

use std::collections::BTreeMap;

use catalog::{Flag, Panel, Property};
use editing::TINTED;
use preview::{Gallery, State, Who};
use project::{Condition, Project, Scale, Style, Value};
use theme_io::Color;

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
/// Один и тот же трек: состояние и цвет у него общие.
const SAME_TRACK: [Panel; 2] = [Panel::Track, Panel::Mixer];

/// Что REAPER показывает в транспорте, пока пользователь этого не выключил.
const SHOWN_IN_TRANSPORT: [Flag; 2] = [Flag::SignatureShown, Flag::RateShown];

/// Трек на общем холсте. Их там несколько, и каждый в своём состоянии: так видно,
/// как тема выглядит в работе.
struct Example {
    who: Who,
    flags: &'static [Flag],
    /// Включённые кнопки.
    on: &'static [&'static str],
    /// Цвет, с которого начинается показ.
    color: Color,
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
        color: Color::new(0x3f, 0x8f, 0xc9),
    },
    Example {
        who: Who {
            name: "Bass",
            number: "2",
        },
        flags: &[Flag::Colored, Flag::HasEffects],
        on: &["solo"],
        color: Color::new(0x4f, 0xa3, 0x6b),
    },
    Example {
        who: Who {
            name: "Vocals",
            number: "3",
        },
        flags: &[Flag::Selected, Flag::Armed, Flag::HasEffects],
        on: &[],
        color: Color::new(0xb4, 0x5f, 0xd0),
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
    /// Меньшее увеличение, с которым широкая панель входит в окно.
    fitted: Option<u8>,
    whole_zoom: u8,
    /// Названия клипов внутри клипа, а не над ним: это выбирают в самом REAPER.
    pub names_inside: bool,
    /// Ширина, которую окно программы отводит холсту, в точках экрана.
    pub room: f32,
    /// У каждой панели свои размеры и состояние: они сохраняются, пока
    /// пользователь переключается между панелями.
    states: BTreeMap<Panel, State>,
    /// Цвета треков холста.
    colors: [Color; TRACKS],
}

impl Stage {
    pub fn new(project: &Project) -> Self {
        let mut states = BTreeMap::from(Panel::ALL.map(|panel| {
            let props = project.panels.get(&panel).map(|design| &design.style.props);
            let side = |side: Property| match props.and_then(|props| props.get(&side)) {
                Some(Value::Number(length)) => *length,
                _ => 0.0,
            };
            let state = State::new(side(Property::Width), side(Property::Height));
            (panel, state)
        }));
        let (width, height) = (states[&Panel::Track].width, states[&Panel::Mixer].height);
        for (panel, state) in &mut states {
            if *panel == Panel::Transport {
                state.flags.extend(SHOWN_IN_TRANSPORT);
            }
            if COLUMN.contains(panel) {
                state.width = width;
            }
            if STRIPS.contains(panel) {
                state.height = height;
            }
        }
        let mut stage = Self {
            whole: true,
            page: Page::Panel,
            panel: Panel::Track,
            example: 0,
            layout: None,
            scale: Scale::Normal,
            zoom: ZOOMS[1],
            fitted: None,
            whole_zoom: ZOOMS[0],
            names_inside: false,
            room: USUAL_ROOM,
            states,
            colors: EXAMPLES.map(|example| example.color),
        };
        // Такая тема рассчитана на цветные треки и без них выглядит не собой.
        let is_in_colors = |panel| {
            let design = project.panels.get(&panel);
            design.is_some_and(|design| editing::tint(design).plain > 0)
        };
        if TINTED.into_iter().all(is_in_colors) {
            stage.show_colors();
        }
        stage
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
        state.track_color = self.colors[example];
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
            self.fitted.unwrap_or(self.zoom)
        }
    }

    pub fn set_zoom(&mut self, zoom: u8) {
        if self.whole {
            self.whole_zoom = zoom;
        } else {
            // Выбранное своими руками действует, даже если панель не входит.
            self.zoom = zoom;
            self.fitted = None;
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
        self.state_of_mut(self.panel)
    }

    fn state_of_mut(&mut self, panel: Panel) -> &mut State {
        self.states.entry(panel).or_insert(State::new(0.0, 0.0))
    }

    /// Переходит к другой панели. Макеты у панелей разные, поэтому выбранный
    /// сбрасывается.
    pub fn open(&mut self, panel: Panel, example: usize) {
        self.page = Page::Panel;
        self.example = example;
        if self.panel != panel {
            self.panel = panel;
            self.layout = None;
            self.fit();
        }
    }

    /// Увеличение, при котором одиночная панель входит в окно, если выбранное
    /// пользователем слишком велико: иначе её часть видна только прокруткой.
    pub fn fit(&mut self) {
        let width = self.settings().width * self.scale.factor();
        let fits = |zoom: &&u8| width * f32::from(**zoom) <= self.room;
        let mut smaller = ZOOMS.iter().rev().filter(|zoom| **zoom < self.zoom);
        let fitted = smaller.clone().find(fits).or(smaller.next_back()).copied();
        let is_needed = !fits(&&self.zoom);
        self.fitted = fitted.filter(|_| is_needed);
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

    /// Цвет открытого трека.
    pub fn track_color(&self) -> Color {
        self.colors[self.example]
    }

    pub fn set_track_color(&mut self, color: Color) {
        self.colors[self.example] = color;
    }

    /// Даёт цвет всем трекам холста.
    pub fn show_colors(&mut self) {
        for panel in SAME_TRACK {
            self.state_of_mut(panel).flags.insert(Flag::Colored);
        }
    }

    /// Включает или выключает состояние панели, а у трека — и его полосы в микшере.
    pub fn toggle(&mut self, flag: Flag) {
        let is_on = self.settings().flags.contains(&flag);
        let own = [self.panel];
        let panels: &[Panel] = match SAME_TRACK.contains(&self.panel) {
            true => &SAME_TRACK,
            false => &own,
        };
        for panel in panels {
            let flags = &mut self.state_of_mut(*panel).flags;
            if is_on {
                flags.remove(&flag);
            } else {
                flags.insert(flag);
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use editing::Tint;

    fn shows_colors(project: &Project) -> bool {
        let stage = Stage::new(project);
        SAME_TRACK
            .iter()
            .all(|panel| stage.state_of(*panel, 0).flags.contains(&Flag::Colored))
    }

    #[test]
    fn a_theme_in_track_colors_opens_with_colored_tracks() {
        let mut project = Project::starter();
        assert!(!shows_colors(&project));
        let tint = Tint {
            plain: 76,
            selected: 153,
        };
        editing::set_tint(&mut project, Panel::Mixer, tint);
        assert!(shows_colors(&project));
        assert!(!shows_colors(&Project::starter()));
    }

    #[test]
    fn the_transport_opens_as_reaper_shows_it() {
        // В REAPER размер такта и скорость воспроизведения видны с самого начала.
        let stage = Stage::new(&Project::starter());
        let flags = stage.state_of(Panel::Transport, 0).flags;
        assert!(flags.contains(&Flag::SignatureShown) && flags.contains(&Flag::RateShown));
        // Их по-прежнему можно выключить.
        let mut stage = stage;
        stage.panel = Panel::Transport;
        stage.toggle(Flag::RateShown);
        assert!(
            !stage
                .state_of(Panel::Transport, 0)
                .flags
                .contains(&Flag::RateShown)
        );
    }

    #[test]
    fn a_wide_panel_opens_small_enough_to_be_seen() {
        let mut stage = Stage::new(&Project::starter());
        stage.whole = false;
        stage.room = 1000.0;
        // Транспорт шириной 900 при двойном увеличении в окно не входит.
        stage.open(Panel::Transport, 0);
        assert_eq!(stage.zoom(), 1);
        // Узкая полоса микшера остаётся крупной.
        stage.open(Panel::Mixer, 0);
        assert_eq!(stage.zoom(), 2);
        // Своё увеличение панель не уменьшает, пока входит в окно.
        stage.set_zoom(4);
        stage.open(Panel::MasterMixer, 0);
        assert_eq!(stage.zoom(), 4);
    }
}
