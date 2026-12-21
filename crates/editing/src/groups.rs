//! Ряды и колонки: собрать, разобрать, переложить элемент.

use catalog::Property;
use project::{Design, Flow, Group, Props, Style, Value};
use walter::Area;

use crate::style::{forget, style_mut, write_visible};
use crate::{Areas, View};

/// Свойства, которые задают место элемента вне группы.
const FREE_PLACE: [Property; 6] = [
    Property::X,
    Property::Y,
    Property::AnchorLeft,
    Property::AnchorTop,
    Property::AnchorRight,
    Property::AnchorBottom,
];
/// Свойства, которые действуют только внутри группы.
const GROUP_PLACE: [Property; 2] = [Property::Grow, Property::Stretch];

/// Группа, в которой лежит элемент или другая группа.
pub fn parent<'a>(design: &'a Design, id: &str) -> Option<&'a Group> {
    let mut groups = design.groups.iter();
    groups.find(|group| group.items.iter().any(|item| item == id))
}

/// Лежит ли элемент, хотя бы и глубоко, в одной из этих групп.
pub(crate) fn within(design: &Design, id: &str, groups: &[String]) -> bool {
    let mut above = parent(design, id);
    // Проверка проекта не допускает петель, но правка не должна в них зависать.
    for _ in &design.groups {
        match above {
            Some(group) if groups.contains(&group.id) => return true,
            Some(group) => above = parent(design, &group.id),
            None => return false,
        }
    }
    false
}

/// Складывает элементы в новую группу; порядок — как они стоят на панели.
/// Возвращает имя группы. Нужны хотя бы два видимых элемента из одного места:
/// оба с панели или оба из одной группы.
pub fn group(design: &mut Design, ids: &[String], areas: &Areas, flow: Flow) -> Option<String> {
    let home = |id: &String| parent(design, id).map(|group| group.id.clone());
    let seen = ids
        .iter()
        .filter_map(|id| Some((id.clone(), areas.get(id)?)));
    let mut items: Vec<(String, Area)> = seen.collect();
    let outer = home(&items.first()?.0);
    if items.len() < 2 || items.iter().any(|(id, _)| home(id) != outer) {
        return None;
    }
    // Начало и конец вдоль группы и удвоенная середина поперёк.
    let span = |area: &Area| match flow {
        Flow::Row => (area.left, area.right, area.top + area.bottom),
        Flow::Column => (area.top, area.bottom, area.left + area.right),
    };
    items.sort_by(|(_, a), (_, b)| span(a).0.total_cmp(&span(b).0));
    let around = areas.around(items.iter().map(|(id, _)| id.as_str()))?;
    let gaps = items.windows(2).map(|pair| {
        let gap = span(&pair[1].1).0 - span(&pair[0].1).1;
        gap.max(0.0).round()
    });
    let gap = gaps.reduce(f32::min).unwrap_or_default();
    let middle = span(&items[0].1).2;

    let mut props = Props::from([(Property::Gap, Value::Number(gap))]);
    if items.iter().all(|(_, area)| span(area).2 == middle) {
        props.insert(Property::CrossAlign, Value::Number(0.5));
    }
    if outer.is_none() {
        props.insert(Property::X, Value::Number(around.left.round()));
        props.insert(Property::Y, Value::Number(around.top.round()));
    }
    let id = free_name(design, flow);
    let items: Vec<String> = items.into_iter().map(|(id, _)| id).collect();
    if let Some(outer) = find(design, outer.as_deref()) {
        let first = outer.items.iter().position(|item| items.contains(item));
        outer.items.retain(|item| !items.contains(item));
        outer.items.insert(first.unwrap_or_default(), id.clone());
    }
    for item in &items {
        if let Some(style) = style_mut(design, item) {
            forget(style, &FREE_PLACE);
        }
    }
    let style = Style {
        props,
        rules: Vec::new(),
    };
    design.groups.push(Group {
        id: id.clone(),
        flow,
        items,
        style,
    });
    Some(id)
}

fn find<'a>(design: &'a mut Design, id: Option<&str>) -> Option<&'a mut Group> {
    let mut groups = design.groups.iter_mut();
    groups.find(|group| Some(group.id.as_str()) == id)
}

fn free_name(design: &Design, flow: Flow) -> String {
    let name = match flow {
        Flow::Row => "row",
        Flow::Column => "column",
    };
    let is_taken = |id: &String| design.groups.iter().any(|group| group.id == *id);
    let mut names = (1..).map(|number| format!("{name}{number}"));
    names
        .find(|id| !is_taken(id))
        .expect("свободный номер найдётся")
}

/// Даёт группе другое имя. `false` — имя пустое или занято.
pub fn rename_group(design: &mut Design, old: &str, new: &str) -> bool {
    let new = new.trim();
    let is_taken = design.elements.iter().any(|element| element.id == new)
        || design.groups.iter().any(|group| group.id == new);
    if new.is_empty() || is_taken {
        return false;
    }
    for group in &mut design.groups {
        if group.id == old {
            new.clone_into(&mut group.id);
        }
        for item in group.items.iter_mut().filter(|item| *item == old) {
            new.clone_into(item);
        }
    }
    true
}

/// Разбирает группу: её элементы остаются там, где видны.
pub fn ungroup(design: &mut Design, id: &str, areas: &Areas, view: &View) {
    let Some(at) = design.groups.iter().position(|group| group.id == id) else {
        return;
    };
    let outer = parent(design, id).map(|group| group.id.clone());
    let items = design.groups.remove(at).items;
    if let Some(outer) = find(design, outer.as_deref()) {
        if let Some(index) = outer.items.iter().position(|item| item == id) {
            outer.items.splice(index..=index, items);
        }
        return;
    }
    for item in items {
        match areas.get(&item) {
            Some(area) => set_place(design, &item, area, view),
            // Скрытый элемент появится у угла панели.
            None => {
                if let Some(style) = style_mut(design, &item) {
                    forget(style, &GROUP_PLACE);
                }
            }
        }
    }
}

/// Кладёт элемент или группу в группу. `index` — место среди остальных её
/// элементов, без самого перекладываемого.
pub fn put(design: &mut Design, id: &str, group: &str, index: usize) {
    if id == group || within(design, group, &[id.to_owned()]) {
        return;
    }
    let was_free = parent(design, id).is_none();
    leave(design, id, group);
    let Some(home) = find(design, Some(group)) else {
        return;
    };
    home.items
        .insert(index.min(home.items.len()), id.to_owned());
    if was_free && let Some(style) = style_mut(design, id) {
        forget(style, &FREE_PLACE);
    }
}

/// Вынимает элемент из группы и ставит на указанное место панели.
pub fn take_out(design: &mut Design, id: &str, area: Area, view: &View) {
    if parent(design, id).is_some() {
        leave(design, id, "");
        set_place(design, id, area, view);
    }
}

/// Убирает элемент из его группы. Опустевшие группы исчезают, кроме `keep`.
pub(crate) fn leave(design: &mut Design, id: &str, keep: &str) {
    for group in &mut design.groups {
        group.items.retain(|item| item != id);
    }
    let is_empty = |group: &Group| group.items.is_empty() && group.id != keep;
    while let Some(at) = design.groups.iter().position(is_empty) {
        let empty = design.groups.remove(at).id;
        for group in &mut design.groups {
            group.items.retain(|item| *item != empty);
        }
    }
}

fn set_place(design: &mut Design, id: &str, area: Area, view: &View) {
    if let Some(style) = style_mut(design, id) {
        forget(style, &GROUP_PLACE);
        forget(style, &FREE_PLACE);
    }
    let number = |value: f32| Value::Number(value.round());
    let place = Props::from([
        (Property::X, number(area.left)),
        (Property::Y, number(area.top)),
        (Property::Width, number(area.right - area.left)),
        (Property::Height, number(area.bottom - area.top)),
    ]);
    write_visible(design, id, view, place);
}

/// Группа под указателем и место в ней, куда лягут перетаскиваемые элементы.
pub fn drop_spot(
    design: &Design,
    areas: &Areas,
    (x, y): (f32, f32),
    moving: &[String],
) -> Option<(String, usize)> {
    let size = |area: Area| (area.right - area.left) * (area.bottom - area.top);
    let under = design.groups.iter().filter_map(|group| {
        let area = areas.get(&group.id)?;
        let is_inside =
            (area.left..=area.right).contains(&x) && (area.top..=area.bottom).contains(&y);
        let is_moving = moving.contains(&group.id) || within(design, &group.id, moving);
        (is_inside && !is_moving).then_some((group, area))
    });
    // Из вложенных групп выбирается самая внутренняя.
    let (group, _) = under.min_by(|(_, a), (_, b)| size(*a).total_cmp(&size(*b)))?;
    let (point, middle): (f32, fn(Area) -> f32) = match group.flow {
        Flow::Row => (x, |area| (area.left + area.right) / 2.0),
        Flow::Column => (y, |area| (area.top + area.bottom) / 2.0),
    };
    let others = group.items.iter().filter(|item| !moving.contains(item));
    let others: Vec<&String> = others.collect();
    let is_after = |item: &&String| areas.get(item).is_some_and(|area| middle(area) > point);
    let index = others.iter().position(is_after).unwrap_or(others.len());
    Some((group.id.clone(), index))
}
