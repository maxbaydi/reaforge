//! Окраска панелей в цвет трека.
//!
//! Цвет трека знает только REAPER, поэтому подмешать его к фону панели нельзя:
//! поверх фона, под всеми элементами, лежит полупрозрачная подложка.

use catalog::{CUSTOM_PREFIX, Flag, Operator, Panel, Property};
use project::{Condition, Design, Paint, Project, Props, Role, Rule, Style, Value};
use theme_io::Color;

use crate::create::{New, add};
use crate::style::{add_rule, style, style_mut};

/// Панели, у которых бывает цвет трека.
pub const TINTED: [Panel; 2] = [Panel::Track, Panel::Mixer];

const NAME: &str = "tint";
/// Затемнение под цветом трека: лежит ниже подложки с цветом.
const SHADE: &str = "shade";
const BLACK: Color = Color::new(0, 0, 0);
const COLORED: Condition = Condition::Flag(Flag::Colored, true);
const SELECTED: Condition = Condition::Flag(Flag::Selected, true);

/// Сколько цвета у подложки: 0 — его нет, 255 — фона под ним не видно.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tint {
    pub plain: u8,
    pub selected: u8,
    /// Насколько панель под цветом трека темнее обычной: без этого яркий цвет,
    /// смешанный с серым фоном, выходит блёклым. 0 — затемнения нет.
    pub shade: u8,
}

fn id() -> String {
    format!("{CUSTOM_PREFIX}{NAME}")
}

fn shade_id() -> String {
    format!("{CUSTOM_PREFIX}{SHADE}")
}

/// Правило, которое затемняет панель трека с цветом, и его затемнение.
fn shade_of(style: &Style) -> Option<(usize, u8)> {
    let darkness = |rule: &Rule| match rule.set.get(&Property::Background) {
        Some(Value::Paint(Paint::Fixed { alpha, .. })) if rule.when.contains(&COLORED) => {
            Some(*alpha)
        }
        _ => None,
    };
    let rules = style.rules.iter().enumerate().rev();
    rules
        .into_iter()
        .find_map(|(at, rule)| Some((at, darkness(rule)?)))
}

/// Непрозрачность, которую правило даёт цвету трека.
fn strength(rule: &Rule) -> Option<u8> {
    match rule.set.get(&Property::Background) {
        Some(Value::Paint(Paint::Track { alpha })) => Some(*alpha),
        _ => None,
    }
}

/// Номер правила, которое красит подложку у обычного или у выделенного трека.
fn rule_for(style: &Style, selected: bool) -> Option<usize> {
    let fits = |rule: &Rule| {
        let is_colored = rule.when.contains(&COLORED) && strength(rule).is_some();
        is_colored && rule.when.contains(&SELECTED) == selected
    };
    style.rules.iter().rposition(fits)
}

/// Нынешняя окраска панели.
pub fn tint(design: &Design) -> Tint {
    let Some(style) = style(design, &id()) else {
        return Tint::default();
    };
    let read = |selected| strength(&style.rules[rule_for(style, selected)?]);
    let plain = read(false).unwrap_or_default();
    let shade = self::style(design, &shade_id()).and_then(shade_of);
    Tint {
        plain,
        selected: read(true).unwrap_or(plain),
        shade: shade.map_or(0, |(_, darkness)| darkness),
    }
}

/// Условия, которые тема добавляет к окраске: обычно это параметр, которым
/// владелец темы отключает её в REAPER. У всех панелей он один.
fn switches(project: &Project) -> Vec<Condition> {
    let own = project.panels.values().filter_map(|design| {
        let style = style(design, &id())?;
        let rule = &style.rules[rule_for(style, false)?];
        let is_switch = |known: &&Condition| matches!(known, Condition::Parameter(..));
        Some(rule.when.iter().filter(is_switch).cloned().collect())
    });
    own.into_iter().next().unwrap_or_default()
}

/// Задаёт окраску панели. Подложка появляется с первой правкой, следующие меняют
/// её же.
pub fn set_tint(project: &mut Project, panel: Panel, tint: Tint) {
    let switches = switches(project);
    if tint != Tint::default() {
        turn_on(project, &switches);
    }
    let design = project.panels.entry(panel).or_default();
    if style(design, &id()).is_none() {
        lay_plate(design, panel, NAME);
    }
    let Some(style) = style_mut(design, &id()) else {
        return;
    };
    let plain = rule_for(style, false).unwrap_or_else(|| {
        let mut when = vec![COLORED];
        when.extend(switches);
        add_rule(style, when)
    });
    let when = style.rules[plain].when.clone();
    let colored = when.clone();
    // Выделенному нужно правило сильнее обычного, то есть следующее за ним.
    let selected = rule_for(style, true).filter(|at| *at > plain);
    let selected = selected.unwrap_or_else(|| {
        let when = when.into_iter().chain([SELECTED]).collect();
        let set = Props::new();
        style.rules.insert(plain + 1, Rule { when, set });
        plain + 1
    });
    for (rule, alpha) in [(plain, tint.plain), (selected, tint.selected)] {
        let paint = Value::Paint(Paint::Track { alpha });
        let set = &mut style.rules[rule].set;
        set.insert(Property::Visible, Value::Flag(true));
        set.insert(Property::Background, paint);
    }
    set_shade(design, panel, tint.shade, colored);
}

/// Затемняет панель под цветом трека при тех же условиях, что и сама окраска.
/// Пока затемнения не просили, лишней подложки в теме нет.
fn set_shade(design: &mut Design, panel: Panel, shade: u8, when: Vec<Condition>) {
    if style(design, &shade_id()).is_none() {
        if shade == 0 {
            return;
        }
        lay_plate(design, panel, SHADE);
    }
    let Some(style) = style_mut(design, &shade_id()) else {
        return;
    };
    let rule = shade_of(style).map_or_else(|| add_rule(style, when), |(at, _)| at);
    let paint = Paint::Fixed {
        color: BLACK,
        alpha: shade,
    };
    let set = &mut style.rules[rule].set;
    set.insert(Property::Visible, Value::Flag(shade > 0));
    set.insert(Property::Background, Value::Paint(paint));
}

/// Кладёт под элементы подложку во всю панель. Пока у трека нет цвета, её не видно.
fn lay_plate(design: &mut Design, panel: Panel, name: &str) {
    let made = add(design, panel, New::Fill, None);
    let element = design.elements.iter_mut().find(|known| known.id == made);
    if let Some(element) = element {
        element.id = format!("{CUSTOM_PREFIX}{name}");
        let props = &mut element.style.props;
        let clear = Paint::Role {
            role: Role::Panel,
            alpha: 0,
        };
        props.insert(Property::Background, Value::Paint(clear));
        props.insert(Property::Visible, Value::Flag(false));
    }
}

/// Включает по умолчанию параметры, без которых окраску не было бы видно.
fn turn_on(project: &mut Project, switches: &[Condition]) {
    for switch in switches {
        let Condition::Parameter(name, Operator::Equal, value) = switch else {
            continue;
        };
        let mut parameters = project.parameters.iter_mut();
        if let Some(parameter) = parameters.find(|known| known.id == *name) {
            parameter.default = *value;
        }
    }
}
