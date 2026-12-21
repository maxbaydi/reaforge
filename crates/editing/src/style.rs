//! Чтение и запись свойств с учётом правил.

use catalog::Property;
use project::{Condition, Design, Props, Rule, Style, Value};

use crate::View;

/// Куда записать значение свойства.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Туда, откуда взято видимое сейчас значение. В выбранном макете правка
    /// остаётся в нём и основной вид не меняет.
    Visible,
    Base,
    /// Правило с этим номером.
    Rule(usize),
}

/// Оформление элемента или группы. Пустое имя — сама панель.
pub fn style<'a>(design: &'a Design, id: &str) -> Option<&'a Style> {
    if id.is_empty() {
        return Some(&design.style);
    }
    let element = design.elements.iter().find(|element| element.id == id);
    let group = design.groups.iter().find(|group| group.id == id);
    element
        .map(|element| &element.style)
        .or(group.map(|group| &group.style))
}

pub fn style_mut<'a>(design: &'a mut Design, id: &str) -> Option<&'a mut Style> {
    if id.is_empty() {
        return Some(&mut design.style);
    }
    let element = design.elements.iter_mut().find(|element| element.id == id);
    let group = design.groups.iter_mut().find(|group| group.id == id);
    element
        .map(|element| &mut element.style)
        .or(group.map(|group| &mut group.style))
}

/// Правило, которое сейчас определяет свойство. `None` — действует основа.
pub fn origin(style: &Style, view: &View, property: Property) -> Option<usize> {
    let sets = |rule: &Rule| rule.set.contains_key(&property) && view.applies(rule);
    style.rules.iter().rposition(sets)
}

/// Значение, которое действует сейчас.
pub fn read(style: &Style, view: &View, property: Property) -> Option<Value> {
    let props = match origin(style, view, property) {
        Some(rule) => &style.rules[rule].set,
        None => &style.props,
    };
    props.get(&property).copied()
}

pub fn write(style: &mut Style, view: &View, target: Target, property: Property, value: Value) {
    let props = match target {
        Target::Base => &mut style.props,
        Target::Rule(index) => match style.rules.get_mut(index) {
            Some(rule) => &mut rule.set,
            None => return,
        },
        Target::Visible => visible_props(style, view, property),
    };
    props.insert(property, value);
}

/// Записывает несколько свойств элемента туда, где они действуют.
pub fn write_visible(design: &mut Design, id: &str, view: &View, props: Props) {
    let Some(style) = style_mut(design, id) else {
        return;
    };
    for (property, value) in props {
        write(style, view, Target::Visible, property, value);
    }
}

/// Убирает значение оттуда, куда записала бы его [`write`]. Дальше действует
/// предыдущее правило, основа или значение REAPER.
pub fn clear(style: &mut Style, view: &View, target: Target, property: Property) {
    let rule = match target {
        Target::Visible => origin(style, view, property),
        Target::Base => None,
        Target::Rule(index) => Some(index),
    };
    let props = match rule {
        Some(index) => style.rules.get_mut(index).map(|rule| &mut rule.set),
        None => Some(&mut style.props),
    };
    if let Some(props) = props {
        props.remove(&property);
    }
}

fn visible_props<'a>(style: &'a mut Style, view: &View, property: Property) -> &'a mut Props {
    let origin = origin(style, view, property);
    let Some(layout) = view.layout.clone().map(Condition::Layout) else {
        return match origin {
            Some(index) => &mut style.rules[index].set,
            None => &mut style.props,
        };
    };
    // Значение может прийти из общего правила. Чтобы не задеть другие макеты,
    // рядом появляется такое же, но только для этого.
    let index = match origin {
        Some(index) if style.rules[index].when.contains(&layout) => index,
        Some(index) => {
            let mut when = vec![layout];
            when.extend(style.rules[index].when.iter().cloned());
            find_or_insert(style, when, index + 1)
        }
        None => {
            let end = style.rules.len();
            find_or_insert(style, vec![layout], end)
        }
    };
    &mut style.rules[index].set
}

/// Правило с этими условиями: готовое или новое на указанном месте.
fn find_or_insert(style: &mut Style, when: Vec<Condition>, at: usize) -> usize {
    if let Some(index) = style.rules.iter().rposition(|rule| rule.when == when) {
        return index;
    }
    let set = Props::new();
    style.rules.insert(at, Rule { when, set });
    at
}

/// Добавляет правило последним, то есть самым сильным, и возвращает его номер.
pub fn add_rule(style: &mut Style, when: Vec<Condition>) -> usize {
    let set = Props::new();
    style.rules.push(Rule { when, set });
    style.rules.len() - 1
}

/// Убирает свойства отовсюду: и из основы, и из правил. Правила, в которых
/// ничего не осталось, исчезают.
pub(crate) fn forget(style: &mut Style, properties: &[Property]) {
    let keep = |property: &Property| !properties.contains(property);
    style.props.retain(|property, _| keep(property));
    for rule in &mut style.rules {
        rule.set.retain(|property, _| keep(property));
    }
    style.rules.retain(|rule| !rule.set.is_empty());
}

pub(crate) fn number(style: &Style, view: &View, property: Property) -> f32 {
    match read(style, view, property) {
        Some(Value::Number(number)) => number,
        _ => 0.0,
    }
}
