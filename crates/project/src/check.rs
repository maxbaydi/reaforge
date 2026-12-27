//! Проверка проекта: что не соберётся в тему и почему.

use std::collections::{HashMap, HashSet};
use std::fmt;

use catalog::{CUSTOM_PREFIX, Flag, Format, Kind, Panel, Property, Unit};

use crate::{
    Condition, Design, MAX_FONTS, Paint, Parameter, Picture, Project, Scale, Shape, Style, Value,
    color_keys,
};

/// Имена, которые занимает REAPER: параметр с таким именем их перекроет.
const WALTER_VARIABLES: [&str; 47] = [
    "w",
    "h",
    "reaper_version",
    "os_type",
    "folderstate",
    "folderdepth",
    "maxfolderdepth",
    "mcp_maxfolderdepth",
    "recarm",
    "tcp_iconsize",
    "mcp_iconsize",
    "mcp_wantextmix",
    "tracknch",
    "trackpanmode",
    "tcp_fxparms",
    "tcp_fxembed",
    "mcp_fxembed",
    "tcp_sends_enabled",
    "tcp_fxlist_enabled",
    "trackpinned",
    "tcp_hidden_overridden",
    "send_cnt",
    "fx_parm_cnt",
    "fx_cnt",
    "recfx_cnt",
    "trackcolor_valid",
    "trackcolor_r",
    "trackcolor_g",
    "trackcolor_b",
    "mixer_visible",
    "track_selected",
    "trackidx",
    "ntracks",
    "trackfixedlanes",
    "trans_flags",
    "trans_docked",
    "trans_center",
    "envcp_type",
    "env_selected",
    // Команды языка.
    "set",
    "clear",
    "reset",
    "front",
    "custom",
    "layout",
    "macro",
    "def",
];

/// Такие окончания REAPER принимает за свойства элемента и отвергает его.
const PROPERTY_NAMES: [&str; 3] = [".color", ".font", ".margin"];

/// С этого начинаются переменные, которые создаёт компилятор.
const COMPILER_PREFIX: &str = "rf_";

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum Fault {
    #[error("такого элемента у панели нет")]
    UnknownElement,
    #[error("имя уже занято")]
    Repeated,
    #[error("своему элементу не заданы надпись и действие")]
    NoCustomPart,
    #[error("имя своего элемента не может кончаться на .color, .font или .margin")]
    PropertyName,
    #[error("свойства {0:?} у элемента нет")]
    NoSuchProperty(Property),
    #[error("недопустимое значение свойства {0:?}")]
    WrongValue(Property),
    #[error("у темы нет шрифта номер {0}")]
    MissingFont(usize),
    #[error("состояния {0:?} на этой панели не бывает")]
    NoSuchFlag(Flag),
    #[error("макета «{0}» нет")]
    UnknownLayout(String),
    #[error("параметра «{0}» нет")]
    UnknownParameter(String),
    #[error("в группе указан элемент «{0}», которого на панели нет")]
    UnknownItem(String),
    #[error("элемент «{0}» уже в другой группе")]
    SharedItem(String),
    #[error("группа вложена сама в себя")]
    GroupLoop,
    #[error("имя параметра: латинские буквы, цифры и «_», не занятое REAPER; границы — по порядку")]
    BadParameter,
    #[error("имя макета пустое, содержит кавычки или кончается масштабом")]
    BadLayoutName,
    #[error("у темы может быть не больше {MAX_FONTS} шрифтов")]
    TooManyFonts,
    #[error("цвет трека действует только на панелях")]
    TrackColor,
    #[error("такого цвета у REAPER нет")]
    UnknownColor,
    #[error("такой картинки у REAPER нет")]
    UnknownImage,
    #[error("вида «{0}» для этой картинки нет")]
    UnknownSkin(String),
    #[error("в проекте нет рисунка «{0}»")]
    UnknownFile(String),
    #[error("масштаб готовой картинки должен быть больше нуля")]
    BadPictureScale,
    #[error("значения «{0}» у этой настройки REAPER нет")]
    UnknownViewChoice(String),
}

/// Ошибка проекта и то, к чему она относится.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub panel: Option<Panel>,
    /// Имя элемента, группы, макета или параметра. У самой панели пустое.
    pub subject: String,
    pub fault: Fault,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(panel) = self.panel {
            write!(f, "{} ", panel.prefix())?;
        }
        if !self.subject.is_empty() {
            write!(f, "{}: ", self.subject)?;
        }
        write!(f, "{}", self.fault)
    }
}

impl Project {
    /// Всё, что мешает собрать тему. Пустой список — тема соберётся.
    pub fn problems(&self) -> Vec<Problem> {
        let mut checker = Checker {
            project: self,
            panel: None,
            problems: Vec::new(),
        };
        if self.fonts.len() > MAX_FONTS {
            checker.report("", Fault::TooManyFonts);
        }
        checker.parameters();
        checker.colors();
        checker.pictures();
        checker.views();
        for (panel, design) in &self.panels {
            checker.panel = Some(*panel);
            checker.design(*panel, design);
        }
        checker.problems
    }
}

struct Checker<'a> {
    project: &'a Project,
    panel: Option<Panel>,
    problems: Vec<Problem>,
}

impl Checker<'_> {
    fn report(&mut self, subject: &str, fault: Fault) {
        self.problems.push(Problem {
            panel: self.panel,
            subject: subject.to_owned(),
            fault,
        });
    }

    fn views(&mut self) {
        for (view, id) in &self.project.reaper {
            if view.choice(id).is_none() {
                let name = serde_json::to_value(view).ok();
                let name = name.as_ref().and_then(|name| name.as_str());
                self.report(
                    name.unwrap_or_default(),
                    Fault::UnknownViewChoice(id.clone()),
                );
            }
        }
    }

    fn parameters(&mut self) {
        let mut known = HashSet::new();
        for parameter in &self.project.parameters {
            if !parameter.is_valid() {
                self.report(&parameter.id, Fault::BadParameter);
            }
            if !known.insert(&parameter.id) {
                self.report(&parameter.id, Fault::Repeated);
            }
        }
    }

    fn colors(&mut self) {
        for (key, paint) in &self.project.colors {
            let mut keys = color_keys().iter();
            if !keys.any(|known| known.key == *key && known.names.is_some()) {
                self.report(key, Fault::UnknownColor);
            }
            self.paint(key, *paint);
        }
        let mut known = HashSet::new();
        for skin in &self.project.art.skins {
            if !known.insert(&skin.id) {
                self.report(&skin.id, Fault::Repeated);
            }
            for paint in skin.shape.paints() {
                self.paint(&skin.id, paint);
            }
        }
    }

    /// Картинки рисуются заранее, а цвет трека известен только REAPER.
    fn paint(&mut self, subject: &str, paint: Paint) {
        if matches!(paint, Paint::Track { .. }) {
            self.report(subject, Fault::TrackColor);
        }
    }

    fn pictures(&mut self) {
        self.paint("folder-shade", self.project.settings.folder_shade);
        let art = &self.project.art;
        for (window, skin) in &art.windows {
            if !self.has_skin(skin, Format::Button) {
                let name = format!("{window:?}").to_lowercase();
                self.report(&name, Fault::UnknownSkin(skin.clone()));
            }
        }
        for (sign, file) in &art.signs {
            if !art.files.contains_key(file) {
                self.report(sign.name(), Fault::UnknownFile(file.clone()));
            }
        }
        let formats = self.project.image_formats();
        let resting: HashSet<String> = self
            .project
            .own_images()
            .filter(|(_, format)| format.is_none())
            .map(|(image, _)| image)
            .collect();
        for (name, picture) in &self.project.art.images {
            match formats.get(name) {
                Some(format) => self.picture(name, *format, picture),
                None if resting.contains(name) => {}
                None => self.report(name, Fault::UnknownImage),
            }
        }
    }

    fn has_skin(&self, id: &str, format: Format) -> bool {
        let mut skins = self.project.art.skins.iter();
        skins.any(|skin| skin.id == id && suits(&skin.shape, format))
    }

    fn picture(&mut self, name: &str, format: Format, picture: &Picture) {
        let art = &self.project.art;
        if let Some(id) = &picture.skin
            && !self.has_skin(id, format)
        {
            self.report(name, Fault::UnknownSkin(id.clone()));
        }
        for paint in [picture.face, picture.ink].into_iter().flatten() {
            self.paint(name, paint);
        }
        for file in picture.files() {
            if !art.files.contains_key(file) {
                self.report(name, Fault::UnknownFile(file.to_owned()));
            }
        }
        let ready = picture.file.as_ref().and_then(|drawing| drawing.ready);
        // Не число — тоже не масштаб.
        if ready.is_some_and(|ready| ready.scale.is_nan() || ready.scale <= 0.0) {
            self.report(name, Fault::BadPictureScale);
        }
    }

    fn design(&mut self, panel: Panel, design: &Design) {
        let mut layouts = HashSet::new();
        for layout in &design.layouts {
            if !is_valid_layout(layout) {
                self.report(layout, Fault::BadLayoutName);
            }
            if !layouts.insert(layout) {
                self.report(layout, Fault::Repeated);
            }
        }
        self.style(panel, design, "", catalog::frame(panel).kind, &design.style);

        let mut ids = HashSet::new();
        for element in &design.elements {
            if !ids.insert(element.id.as_str()) {
                self.report(&element.id, Fault::Repeated);
                continue;
            }
            let is_custom = element.id.starts_with(CUSTOM_PREFIX);
            if is_custom && element.custom.is_none() {
                self.report(&element.id, Fault::NoCustomPart);
            }
            if is_custom && PROPERTY_NAMES.iter().any(|name| element.id.ends_with(name)) {
                self.report(&element.id, Fault::PropertyName);
            }
            match catalog::kind(panel, &element.id) {
                Some(kind) => self.style(panel, design, &element.id, kind, &element.style),
                None => self.report(&element.id, Fault::UnknownElement),
            }
        }
        for group in &design.groups {
            if !ids.insert(group.id.as_str()) {
                self.report(&group.id, Fault::Repeated);
            }
            self.style(panel, design, &group.id, Kind::Group, &group.style);
        }
        self.groups(design, &ids);
    }

    fn groups(&mut self, design: &Design, ids: &HashSet<&str>) {
        let mut parents: HashMap<&str, &str> = HashMap::new();
        for group in &design.groups {
            for item in &group.items {
                if !ids.contains(item.as_str()) {
                    self.report(&group.id, Fault::UnknownItem(item.clone()));
                } else if parents.contains_key(item.as_str()) {
                    self.report(&group.id, Fault::SharedItem(item.clone()));
                } else {
                    parents.insert(item, &group.id);
                }
            }
        }
        for group in &design.groups {
            let mut above = parents.get(group.id.as_str());
            // Цепочка длиннее числа групп ходит по кругу.
            for _ in &design.groups {
                above = above.and_then(|parent| match *parent == group.id {
                    true => {
                        self.report(&group.id, Fault::GroupLoop);
                        None
                    }
                    false => parents.get(parent),
                });
            }
        }
    }

    fn style(&mut self, panel: Panel, design: &Design, id: &str, kind: Kind, style: &Style) {
        self.props(id, kind, &style.props);
        for rule in &style.rules {
            for condition in &rule.when {
                self.condition(panel, design, id, condition);
            }
            self.props(id, kind, &rule.set);
        }
    }

    fn props(&mut self, id: &str, kind: Kind, props: &crate::Props) {
        for (&property, value) in props {
            if !kind.accepts(property) {
                self.report(id, Fault::NoSuchProperty(property));
            } else if !fits(property, value) {
                self.report(id, Fault::WrongValue(property));
            } else if let (Unit::Font, Value::Number(number)) = (property.unit(), value) {
                let number = *number as usize;
                if number > self.project.fonts.len() {
                    self.report(id, Fault::MissingFont(number));
                }
            }
        }
    }

    fn condition(&mut self, panel: Panel, design: &Design, id: &str, condition: &Condition) {
        match condition {
            Condition::Layout(name) if !design.layouts.contains(name) => {
                self.report(id, Fault::UnknownLayout(name.clone()));
            }
            Condition::Flag(flag, _) if flag.test(panel).is_none() => {
                self.report(id, Fault::NoSuchFlag(*flag));
            }
            Condition::Parameter(name, ..)
                if !self
                    .project
                    .parameters
                    .iter()
                    .any(|known| known.id == *name) =>
            {
                self.report(id, Fault::UnknownParameter(name.clone()));
            }
            _ => {}
        }
    }
}

/// Рисует ли вид этого рода такие картинки.
pub fn suits(shape: &Shape, format: Format) -> bool {
    match shape {
        Shape::Button(_) => format == Format::Button,
        Shape::Fader(_) => matches!(format, Format::Groove(_) | Format::Thumb(_)),
        Shape::Knob(_) => format == Format::Knob,
        Shape::Meter(_) => matches!(
            format,
            Format::Strip(_) | Format::Clip(_) | Format::Well | Format::Overlay
        ),
        Shape::Row(_) => format == Format::Row,
        Shape::Plate(_) => format == Format::Backdrop,
        Shape::Item(_) => format == Format::Item,
        Shape::Scroll(_) => format == Format::Scrollbar,
    }
}

/// Подходит ли значение единице свойства.
fn fits(property: Property, value: &Value) -> bool {
    match (property.unit(), value) {
        (Unit::Flag, Value::Flag(_)) | (Unit::Paint, Value::Paint(_)) => true,
        (Unit::Pixels, Value::Number(number)) => number.is_finite(),
        (Unit::Factor, Value::Number(number)) => match property {
            Property::Grow => number.is_finite() && *number >= 0.0,
            _ => (0.0..=1.0).contains(number),
        },
        (Unit::Mode, Value::Number(number)) => {
            let smallest = match property {
                Property::ChannelFit => -2.0,
                _ => -1.0,
            };
            number.fract() == 0.0 && (smallest..=1.0).contains(number)
        }
        (Unit::Font, Value::Number(number)) => number.fract() == 0.0 && *number >= 1.0,
        _ => false,
    }
}

impl Parameter {
    /// Примет ли REAPER параметр с таким именем и границами.
    pub fn is_valid(&self) -> bool {
        let id = self.id.as_str();
        let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        id.starts_with(|c: char| c.is_ascii_lowercase())
            && id.chars().all(allowed)
            && !id.starts_with(COMPILER_PREFIX)
            && !WALTER_VARIABLES.contains(&id)
            && self.min <= self.default
            && self.default <= self.max
    }
}

fn is_valid_layout(name: &str) -> bool {
    let scaled = |scale: &Scale| name.ends_with(&format!("{}%", scale.percent()));
    !name.trim().is_empty()
        && name.trim() == name
        && !name.contains(|c: char| c.is_control() || c == '"')
        && !Scale::ALL.iter().any(scaled)
}
