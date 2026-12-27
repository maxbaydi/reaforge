//! Накладки фейдера с заливкой.
//!
//! Заливка — длинный выступ движка в сторону начала хода, и REAPER нигде его не
//! обрезает: от начала фейдера до края панели выступ лёг бы поверх фона. Тема
//! закрывает это место накладками. Они лежат сразу над фейдером и повторяют
//! то, что лежит под ним во всю панель: её фон и подложки, например окраску в
//! цвет трека. Всё, что должно быть видно перед фейдером, лежит в слоях выше.
//!
//! Трек внутри папки REAPER сдвигает вправо, а отступ слева закрашивает сам:
//! фоном панели и затенением. Выступ доходит и туда, поэтому у треков есть ещё
//! две накладки — от края окна до начала панели.

use std::collections::BTreeMap;

use catalog::{Axis, CUSTOM_PREFIX, Flag, Format, Kind, Panel, Property};
use project::{Art, Condition, Custom, Design, Element, Project, Props, Rule, Style, Value};

/// Начало имени накладки: за ним идут имя фейдера и номер слоя снизу.
const NAME: &str = "rf_cover";
/// Свойства подложки, которые накладка повторяет. Место у неё своё.
const REPEATED: [Property; 2] = [Property::Background, Property::Visible];
/// Окончание имени накладки отступа перед номером слоя.
const INDENT: &str = "in";
/// Докуда тянется накладка отступа влево от панели: дальше окно кончается.
const INDENT_REACH: u32 = 2000;
/// Свойства, которыми подложка занимает всю панель.
const WHOLE: [(Property, f32); 4] = [
    (Property::X, 0.0),
    (Property::Y, 0.0),
    (Property::AnchorLeft, 0.0),
    (Property::AnchorTop, 0.0),
];

/// Что закрывает накладка.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Zone {
    /// Панель от её края до начала фейдера.
    Before,
    /// Отступ вложенного трека слева от панели.
    Indent,
}

/// Накладка: чей выступ она закрывает и где.
pub(crate) struct Cover {
    pub fader: String,
    pub zone: Zone,
}

/// Панель с накладками.
pub(crate) struct Covered {
    pub design: Design,
    pub covers: BTreeMap<String, Cover>,
}

/// Добавляет накладки над каждым фейдером с заливкой.
pub(crate) fn covered(project: &Project, panel: Panel, design: &Design) -> Covered {
    let art = &project.art;
    let mut elements = Vec::with_capacity(design.elements.len());
    let mut covers = BTreeMap::new();
    for (index, element) in design.elements.iter().enumerate() {
        if is_filled(art, panel, element) {
            let below = &design.elements[index + 1..];
            let underlays = below.iter().filter(|below| is_underlay(design, below));
            // Сверху вниз, как в списке слоёв; нижний слой — фон самой панели.
            let repeat = |under: &Element| repeated(&under.style, &REPEATED);
            let mut before: Vec<Style> = underlays.map(repeat).collect();
            before.push(frame(art, panel));
            let shade = Value::Paint(project.settings.folder_shade);
            let indent = match panel {
                Panel::Track => vec![fill(shade), frame(art, panel)],
                _ => Vec::new(),
            };
            let name = element.id.replace('.', "_");
            for (zone, mark, layers) in [(Zone::Before, "", before), (Zone::Indent, INDENT, indent)]
            {
                let count = layers.len();
                for (place, style) in layers.into_iter().enumerate() {
                    let number = count - 1 - place;
                    let id = format!("{CUSTOM_PREFIX}{NAME}_{name}_{mark}{number}");
                    let fader = element.id.clone();
                    covers.insert(id.clone(), Cover { fader, zone });
                    elements.push(Element {
                        id,
                        custom: Some(Custom::default()),
                        style,
                    });
                }
            }
        }
        elements.push(element.clone());
    }
    let design = Design {
        elements,
        ..design.clone()
    };
    Covered { design, covers }
}

/// Место накладки в командах WALTER: от начала фейдера `fader` до края панели
/// или от края панели до края окна. Привязка краёв берётся у фейдера, поэтому
/// накладка движется вместе с ним.
pub(crate) fn area(panel: Panel, fader: &str, zone: Zone) -> String {
    let part = |index: usize| format!("{fader}{{{index}}}");
    let [x, y, width, height, left, top, right, bottom] = std::array::from_fn(part);
    match (panel.fill_axis(), zone) {
        (_, Zone::Indent) => {
            format!("[-{INDENT_REACH} {y} {INDENT_REACH} {height} 0 {top} 0 {bottom}]")
        }
        (Axis::Horizontal, Zone::Before) => {
            format!("[0 {y} {x} {height} 0 {top} {left} {bottom}]")
        }
        (Axis::Vertical, Zone::Before) => {
            let size = format!("{}.size{{1}}", panel.prefix());
            let start = format!("[{x} {y} {width} {size} {left} {bottom} {right} 1]");
            format!("- - + {start} [0 {height}] [0 0 0 {y}] [0 0 0 {height}]")
        }
    }
}

fn number(props: &Props, property: Property) -> Option<f32> {
    match props.get(&property) {
        Some(Value::Number(value)) => Some(*value),
        _ => None,
    }
}

/// Может ли REAPER нарисовать за движком элемента заливку: это фейдер панели,
/// у которого картинка движка — вид с заливкой.
fn is_filled(art: &Art, panel: Panel, element: &Element) -> bool {
    let Some(known) = catalog::element(panel, &element.id) else {
        return false;
    };
    let thumb = Some(Format::Thumb(panel.fill_axis()));
    let mut images = known.images.iter();
    let image = images.find(|image| image.format(known.kind) == thumb);
    let rules = element.style.rules.iter().map(|rule| &rule.set);
    let mut modes = std::iter::once(&element.style.props).chain(rules);
    // Ручке заливка не положена: у неё лента кадров, а не движок.
    let is_fader = modes.any(|props| number(props, Property::Knob).unwrap_or(0.0) <= 0.0);
    known.kind == Kind::Fader && is_fader && image.is_some_and(|image| art.is_filled(image.name))
}

/// Свой элемент без текста и действия, который занимает всю панель.
fn is_underlay(design: &Design, element: &Element) -> bool {
    let is_fill = element.id.starts_with(CUSTOM_PREFIX)
        && element
            .custom
            .as_ref()
            .is_some_and(|custom| *custom == Custom::default());
    let grouped = design
        .groups
        .iter()
        .any(|group| group.items.contains(&element.id));
    let props = &element.style.props;
    let same = |property| number(props, property) == number(&design.style.props, property);
    let stays =
        |(property, usual): &(Property, f32)| number(props, *property).unwrap_or(*usual) == *usual;
    let follows = |property| number(props, property) == Some(1.0);
    is_fill
        && !grouped
        && same(Property::Width)
        && same(Property::Height)
        && WHOLE.iter().all(stays)
        && follows(Property::AnchorRight)
        && follows(Property::AnchorBottom)
}

/// Выбранные свойства оформления вместе с правилами, которые их меняют.
pub(crate) fn repeated(style: &Style, properties: &[Property]) -> Style {
    let kept = |props: &Props| -> Props {
        let kept = props
            .iter()
            .filter(|(property, _)| properties.contains(property));
        kept.map(|(property, value)| (*property, *value)).collect()
    };
    let rule = |rule: &Rule| {
        let set = kept(&rule.set);
        (!set.is_empty()).then(|| Rule {
            when: rule.when.clone(),
            set,
        })
    };
    Style {
        props: kept(&style.props),
        rules: style.rules.iter().filter_map(rule).collect(),
    }
}

/// Сплошной цвет без правил.
fn fill(paint: Value) -> Style {
    Style {
        props: Props::from([(Property::Background, paint)]),
        rules: Vec::new(),
    }
}

/// Цвет фона самой панели во всех её состояниях.
fn frame(art: &Art, panel: Panel) -> Style {
    let images = catalog::frame(panel).images;
    let paint = |state: &str| Value::Paint(art.frame_paint(panel, state));
    let usual = images.first().map_or("", |image| image.state);
    let when = |state: &str| -> Vec<Condition> {
        let flags = [("folder", Flag::Folder), ("selected", Flag::Selected)];
        let named = flags.iter().filter(|(name, _)| state.contains(name));
        named
            .map(|(_, flag)| Condition::Flag(*flag, true))
            .collect()
    };
    let mut states: Vec<&str> = images.iter().skip(1).map(|image| image.state).collect();
    // Правило с двумя условиями сильнее правил с одним: оно идёт последним.
    states.sort_by_key(|state| when(state).len());
    let differ = states.iter().any(|state| paint(state) != paint(usual));
    let rule = |state: &&str| Rule {
        when: when(state),
        set: Props::from([(Property::Background, paint(state))]),
    };
    Style {
        props: Props::from([(Property::Background, paint(usual))]),
        rules: match differ {
            true => states.iter().map(rule).collect(),
            false => Vec::new(),
        },
    }
}
