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

/// Ширина края группы, в пикселях темы, и какую долю тонкой группы он занимает.
const EDGE: f32 = 6.0;
const EDGE_SHARE: f32 = 0.25;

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
/// Возвращает имя группы. Нужны хотя бы два элемента из одного места: оба с
/// панели или оба из одной группы. На панели хотя бы один должен быть виден,
/// иначе группе негде встать; внутри группы место считает она сама.
pub fn group(design: &mut Design, ids: &[String], areas: &Areas, flow: Flow) -> Option<String> {
    let home = |id: &String| parent(design, id).map(|group| group.id.clone());
    let outer = home(ids.first()?);
    if ids.len() < 2 || ids.iter().any(|id| home(id) != outer) {
        return None;
    }
    // Начало и конец вдоль группы и удвоенная середина поперёк.
    let span = |area: &Area| match flow {
        Flow::Row => (area.left, area.right, area.top + area.bottom),
        Flow::Column => (area.top, area.bottom, area.left + area.right),
    };
    // У скрытого элемента места нет: он встаёт за тем, за кем шёл у себя дома.
    let mut start = f32::NEG_INFINITY;
    let mut items = Vec::new();
    for id in neighbours(design, outer.as_deref()) {
        if !ids.contains(&id) {
            continue;
        }
        let area = areas.get(&id);
        if let Some(area) = &area {
            start = span(area).0;
        }
        items.push((id, area, start));
    }
    items.sort_by(|(.., a), (.., b)| a.total_cmp(b));
    let seen: Vec<(&str, Area)> = items
        .iter()
        .filter_map(|(id, area, _)| Some((id.as_str(), (*area)?)))
        .collect();
    let around = areas.around(seen.iter().map(|(id, _)| *id));
    if outer.is_none() && around.is_none() {
        return None;
    }
    let gaps = seen.windows(2).map(|pair| {
        let gap = span(&pair[1].1).0 - span(&pair[0].1).1;
        gap.max(0.0).round()
    });
    let gap = gaps.reduce(f32::min).unwrap_or_default();
    let middles: Vec<f32> = seen.iter().map(|(_, area)| span(area).2).collect();
    let is_level = !middles.is_empty() && middles.iter().all(|middle| *middle == middles[0]);

    let mut props = Props::from([(Property::Gap, Value::Number(gap))]);
    if is_level {
        props.insert(Property::CrossAlign, Value::Number(0.5));
    }
    if let (None, Some(around)) = (&outer, around) {
        props.insert(Property::X, Value::Number(around.left.round()));
        props.insert(Property::Y, Value::Number(around.top.round()));
    }
    let id = free_name(design, flow);
    let items: Vec<String> = items.into_iter().map(|(id, ..)| id).collect();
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

/// Всё, что лежит в одном месте — в группе или прямо на панели, — по порядку.
fn neighbours(design: &Design, home: Option<&str>) -> Vec<String> {
    if let Some(home) = home {
        let mut groups = design.groups.iter();
        return groups
            .find(|group| group.id == home)
            .map(|group| group.items.clone())
            .unwrap_or_default();
    }
    let elements = design.elements.iter().map(|element| &element.id);
    let groups = design.groups.iter().map(|group| &group.id);
    let free = |id: &&String| parent(design, id.as_str()).is_none();
    elements.chain(groups).filter(free).cloned().collect()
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

/// Кладёт элементы и группы в группу, одни за другими. `index` — место среди
/// остальных её элементов, без самих перекладываемых.
pub fn put(design: &mut Design, ids: &[String], group: &str, index: usize) {
    let can_move = |id: &String| {
        // Содержимое переезжает вместе со своей группой.
        let follows = within(design, id, ids);
        let holds = id == group || within(design, group, std::slice::from_ref(id));
        !follows && !holds
    };
    let ids: Vec<String> = ids.iter().filter(|id| can_move(id)).cloned().collect();
    let Some(home) = find(design, Some(group)) else {
        return;
    };
    let others = home.items.iter().filter(|item| !ids.contains(item));
    let below: Vec<String> = others.skip(index).cloned().collect();
    for id in &ids {
        if parent(design, id).is_none()
            && let Some(style) = style_mut(design, id)
        {
            forget(style, &FREE_PLACE);
        }
        leave(design, id, group);
    }
    if let Some(home) = find(design, Some(group)) {
        let at = home.items.iter().position(|item| below.contains(item));
        let at = at.unwrap_or(home.items.len());
        home.items.splice(at..at, ids);
    }
}

/// Вынимает элемент из группы и ставит на указанное место панели.
pub fn take_out(design: &mut Design, id: &str, area: Area, view: &View) {
    if parent(design, id).is_some() {
        leave(design, id, "");
        set_place(design, id, area, view);
    }
}

/// Вынимает элементы из их групп на панель: каждый остаётся там, где стоял.
pub fn release(design: &mut Design, ids: &[String], areas: &Areas, view: &View) {
    for id in ids {
        if let Some(area) = areas.get(id) {
            take_out(design, id, area, view);
        }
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
///
/// Край вложенной группы означает «рядом с ней»: ряды стоят вплотную, и в щель
/// между ними указателем не попасть.
pub fn drop_spot(
    design: &Design,
    areas: &Areas,
    point: (f32, f32),
    moving: &[String],
) -> Option<(String, usize)> {
    let size = |area: Area| (area.right - area.left) * (area.bottom - area.top);
    let under = design.groups.iter().filter_map(|group| {
        let area = areas.get(&group.id)?;
        let is_inside = [Flow::Row, Flow::Column].into_iter().all(|flow| {
            let (start, end) = span(area, flow);
            (start..=end).contains(&along(point, flow))
        });
        let is_moving = moving.contains(&group.id) || within(design, &group.id, moving);
        (is_inside && !is_moving).then_some((group, area))
    });
    // Из вложенных групп выбирается самая внутренняя.
    let (mut group, _) = under.min_by(|(_, a), (_, b)| size(*a).total_cmp(&size(*b)))?;
    // Проверка проекта не допускает петель, но правка не должна в них зависать.
    for _ in &design.groups {
        // Своя группа держит элемент до самого края: порядок в ней меняют чаще.
        let is_own = group.items.iter().any(|item| moving.contains(item));
        let outer = parent(design, &group.id).filter(|outer| {
            let area = areas.get(&group.id);
            area.is_some_and(|area| is_edge(span(area, outer.flow), along(point, outer.flow)))
        });
        match outer {
            Some(outer) if !is_own => group = outer,
            _ => break,
        }
    }
    let middle = |area| {
        let (start, end) = span(area, group.flow);
        f32::midpoint(start, end)
    };
    let others = group.items.iter().filter(|item| !moving.contains(item));
    let others: Vec<&String> = others.collect();
    let is_after = |item: &&String| {
        let area = areas.get(item);
        area.is_some_and(|area| middle(area) > along(point, group.flow))
    };
    let index = others.iter().position(is_after).unwrap_or(others.len());
    Some((group.id.clone(), index))
}

/// Начало и конец места вдоль ряда или колонки.
fn span(area: Area, flow: Flow) -> (f32, f32) {
    match flow {
        Flow::Row => (area.left, area.right),
        Flow::Column => (area.top, area.bottom),
    }
}

fn along((x, y): (f32, f32), flow: Flow) -> f32 {
    match flow {
        Flow::Row => x,
        Flow::Column => y,
    }
}

fn is_edge((start, end): (f32, f32), point: f32) -> bool {
    let edge = EDGE.min((end - start) * EDGE_SHARE);
    point < start + edge || point > end - edge
}
