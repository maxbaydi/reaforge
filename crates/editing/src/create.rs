//! Добавление и удаление элементов.

use catalog::{CUSTOM_PREFIX, Kind, Panel, Property};
use project::{Custom, Design, Element, Paint, Project, Props, Role, Style, Value};

use crate::groups::leave;

/// Что добавить на панель.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum New {
    /// Элемент REAPER из справочника.
    Known(&'static str),
    /// Своя надпись.
    Text,
    /// Своя кнопка с действием.
    Button,
    /// Цветная подложка.
    Fill,
    /// Рисунок: украшение, текстура, пластина.
    Picture,
}

/// Действие новой кнопки — «Показать список действий». Без действия элемент был
/// бы надписью.
const FIRST_ACTION: &str = "40605";
const FIRST_TEXT: &str = "Text";
/// Сторона нового рисунка.
const PICTURE_SIDE: f32 = 40.0;

/// Элементы REAPER, которых на панели ещё нет.
pub fn available(design: &Design, panel: Panel) -> impl Iterator<Item = &'static catalog::Element> {
    let is_new = |known: &&catalog::Element| {
        let mut elements = design.elements.iter();
        !elements.any(|element| element.id == known.id)
    };
    catalog::elements(panel).filter(is_new)
}

/// Добавляет элемент серединой в точку `at`, без неё — в середину панели.
/// Подложка ложится под все элементы, остальное — поверх. Возвращает имя.
pub fn add(design: &mut Design, panel: Panel, new: New, at: Option<(f32, f32)>) -> String {
    let side = |side| match design.style.props.get(&side) {
        Some(Value::Number(length)) => *length,
        _ => 0.0,
    };
    let whole = (side(Property::Width), side(Property::Height));
    let (base, custom, mut props) = match new {
        New::Known(id) => (id, None, known_props(panel, id)),
        New::Text => {
            let text = FIRST_TEXT.into();
            let custom = Custom {
                text,
                ..Custom::default()
            };
            ("text", Some(custom), text_props(60.0, 18.0, 0.0))
        }
        New::Button => {
            let action = FIRST_ACTION.into();
            let custom = Custom {
                action,
                ..Custom::default()
            };
            ("button", Some(custom), size_props(20.0, 20.0))
        }
        New::Fill => ("fill", Some(Custom::default()), fill_props(whole)),
        New::Picture => {
            let custom = Custom {
                picture: true,
                ..Custom::default()
            };
            (
                "picture",
                Some(custom),
                size_props(PICTURE_SIDE, PICTURE_SIDE),
            )
        }
    };
    if new != New::Fill {
        let (x, y) = at.unwrap_or((whole.0 / 2.0, whole.1 / 2.0));
        for (center, start, length) in [
            (x, Property::X, Property::Width),
            (y, Property::Y, Property::Height),
        ] {
            // У списков микшера своего места нет.
            if let Some(Value::Number(length)) = props.get(&length) {
                let value = (center - length / 2.0).round().max(0.0);
                props.insert(start, Value::Number(value));
            }
        }
    }
    let id = match new {
        New::Known(id) => id.to_owned(),
        _ => own_name(design, base),
    };
    let style = Style {
        props,
        rules: Vec::new(),
    };
    let place = match new {
        New::Fill => design.elements.len(),
        _ => 0,
    };
    let element = Element {
        id: id.clone(),
        custom,
        style,
    };
    design.elements.insert(place, element);
    id
}

/// Копия своего элемента рядом с ним. Элементы REAPER бывают только в одном
/// экземпляре.
pub fn duplicate(design: &mut Design, id: &str) -> Option<String> {
    /// Насколько копия сдвинута от образца.
    const OFFSET: f32 = 8.0;
    let at = design
        .elements
        .iter()
        .position(|element| element.id == id)?;
    let mut copy = design.elements[at].clone();
    let base = copy.id.strip_prefix(CUSTOM_PREFIX)?;
    let base = base.trim_end_matches(|c: char| c.is_ascii_digit());
    copy.id = own_name(design, base);
    for side in [Property::X, Property::Y] {
        let old = match copy.style.props.get(&side) {
            Some(Value::Number(old)) => *old,
            _ => 0.0,
        };
        copy.style.props.insert(side, Value::Number(old + OFFSET));
    }
    let id = copy.id.clone();
    design.elements.insert(at, copy);
    Some(id)
}

/// То же вместе с оформлением картинки: копия выглядит так же, как образец.
pub fn copy(project: &mut Project, panel: Panel, id: &str) -> Option<String> {
    let copy = duplicate(project.panels.get_mut(&panel)?, id)?;
    let images = &mut project.art.images;
    if let Some(picture) = images.get(&catalog::custom_image(panel, id)).cloned() {
        images.insert(catalog::custom_image(panel, &copy), picture);
    }
    Some(copy)
}

/// Удаляет элементы, а группы — вместе с содержимым.
pub fn remove(design: &mut Design, ids: &[String]) {
    let mut gone: Vec<String> = ids.to_vec();
    let mut next = 0;
    while let Some(id) = gone.get(next) {
        let group = design.groups.iter().find(|group| group.id == *id);
        let items = group.map_or_else(Vec::new, |group| group.items.clone());
        gone.extend(items);
        next += 1;
    }
    for id in &gone {
        leave(design, id, "");
    }
    design.groups.retain(|group| !gone.contains(&group.id));
    design
        .elements
        .retain(|element| !gone.contains(&element.id));
}

fn own_name(design: &Design, base: &str) -> String {
    let is_taken = |id: &String| design.elements.iter().any(|element| element.id == *id);
    let mut names = (1..).map(|number| format!("{CUSTOM_PREFIX}{base}{number}"));
    names
        .find(|id| !is_taken(id))
        .expect("свободный номер найдётся")
}

fn size_props(width: f32, height: f32) -> Props {
    Props::from([
        (Property::Width, Value::Number(width)),
        (Property::Height, Value::Number(height)),
    ])
}

fn text_props(width: f32, height: f32, align: f32) -> Props {
    let mut props = size_props(width, height);
    props.extend([
        (Property::Font, Value::Number(1.0)),
        (Property::Color, Value::Paint(Paint::role(Role::Text))),
        (Property::Align, Value::Number(align)),
    ]);
    props
}

fn fill_props((width, height): (f32, f32)) -> Props {
    let mut props = size_props(width, height);
    props.extend([
        (Property::X, Value::Number(0.0)),
        (Property::Y, Value::Number(0.0)),
        (Property::AnchorRight, Value::Number(1.0)),
        (Property::AnchorBottom, Value::Number(1.0)),
        (Property::Background, Value::Paint(Paint::role(Role::Panel))),
    ]);
    props
}

fn fader_props(width: f32, height: f32, knob: f32) -> Props {
    let mut props = size_props(width, height);
    props.insert(Property::Knob, Value::Number(knob));
    props
}

fn list_props(mut props: Props) -> Props {
    props.insert(Property::Font, Value::Number(1.0));
    props.insert(Property::RowHeight, Value::Number(18.0));
    props
}

/// Размер и оформление, с которых удобно начинать.
fn known_props(panel: Panel, id: &str) -> Props {
    let is_mixer = matches!(panel, Panel::Mixer | Panel::MasterMixer);
    let Some(kind) = catalog::kind(panel, id) else {
        return Props::new();
    };
    match (kind, id) {
        (Kind::Button, "fx" | "env" | "io" | "recmode") => size_props(24.0, 20.0),
        (Kind::Button, "fxbyp") => size_props(12.0, 20.0),
        (Kind::Button, "automode") => size_props(40.0, 24.0),
        (Kind::Button, _) if panel == Panel::Transport => size_props(28.0, 28.0),
        (Kind::Button, _) => size_props(20.0, 20.0),
        (Kind::Fader, "pan" | "width") if is_mixer => fader_props(30.0, 30.0, 1.0),
        (Kind::Fader, "pan" | "width") => fader_props(20.0, 20.0, 1.0),
        (Kind::Fader, _) if is_mixer => fader_props(30.0, 140.0, -1.0),
        (Kind::Fader, _) => fader_props(100.0, 20.0, -1.0),
        (Kind::TrackMeter, _) if is_mixer => size_props(18.0, 140.0),
        (Kind::TrackMeter, _) => size_props(14.0, 60.0),
        (Kind::MasterMeter, _) => size_props(22.0, 60.0),
        (Kind::MasterMixerMeter, _) => size_props(34.0, 140.0),
        (Kind::StatusText, _) => {
            let mut props = text_props(220.0, 32.0, 0.5);
            props.remove(&Property::Font);
            props.insert(Property::Background, Value::Paint(Paint::role(Role::Field)));
            props
        }
        (Kind::PlainText, _) => {
            let mut props = text_props(60.0, 24.0, 0.0);
            props.remove(&Property::Align);
            props
        }
        (Kind::Text, "label") => text_props(100.0, 20.0, 0.0),
        (Kind::Text, "trackidx") => text_props(20.0, 18.0, 0.5),
        (Kind::Text, "volume.label" | "pan.label" | "width.label") => {
            text_props(48.0, 18.0, if is_mixer { 0.5 } else { 1.0 })
        }
        (Kind::Text, _) => text_props(60.0, 20.0, 0.0),
        (Kind::List | Kind::ParameterList, _) => list_props(size_props(100.0, 54.0)),
        (Kind::InnerList, _) => list_props(Props::new()),
        (Kind::Area, _) => size_props(76.0, 100.0),
        (Kind::Tint, _) => Props::from([(Property::Color, Value::Paint(Paint::role(Role::Field)))]),
        (Kind::Group | Kind::Frame | Kind::TrackFrame | Kind::TransportFrame, _) => Props::new(),
    }
}
