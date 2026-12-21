//! Выравнивание, равные промежутки и слои.

use project::{Design, Flow};
use walter::Area;

use crate::groups::parent;
use crate::place::shift;
use crate::{Areas, View};

/// Край или середина прямоугольника.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    CenterX,
    Right,
    Top,
    CenterY,
    Bottom,
}

impl Edge {
    pub(crate) fn of(self, area: Area) -> f32 {
        match self {
            Self::Left => area.left,
            Self::CenterX => (area.left + area.right) / 2.0,
            Self::Right => area.right,
            Self::Top => area.top,
            Self::CenterY => (area.top + area.bottom) / 2.0,
            Self::Bottom => area.bottom,
        }
    }

    /// Направляющая через этот край идёт сверху вниз.
    pub fn is_vertical_line(self) -> bool {
        matches!(self, Self::Left | Self::CenterX | Self::Right)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Top,
    Up,
    Down,
    Bottom,
}

/// Выравнивает элементы по краю самого выделения, а единственный — по панели.
/// Место внутри группы назначает она, поэтому такие элементы не двигаются.
pub fn align(design: &mut Design, ids: &[String], areas: &Areas, view: &View, edge: Edge) {
    let free = free(design, ids, areas);
    let around = match free.as_slice() {
        [_] => Some(Area {
            left: 0.0,
            top: 0.0,
            right: view.width,
            bottom: view.height,
        }),
        _ => areas.around(free.iter().map(|(id, _)| id.as_str())),
    };
    let Some(around) = around else { return };
    for (id, area) in free {
        let delta = edge.of(around) - edge.of(area);
        let (dx, dy) = match edge.is_vertical_line() {
            true => (delta, 0.0),
            false => (0.0, delta),
        };
        shift(design, &[id], view, dx, dy);
    }
}

/// Делает промежутки между элементами равными; крайние остаются на месте.
pub fn distribute(design: &mut Design, ids: &[String], areas: &Areas, view: &View, flow: Flow) {
    let span = |area: Area| match flow {
        Flow::Row => (area.left, area.right),
        Flow::Column => (area.top, area.bottom),
    };
    let mut free = free(design, ids, areas);
    free.sort_by(|(_, a), (_, b)| span(*a).0.total_cmp(&span(*b).0));
    let (Some((_, first)), Some((_, last))) = (free.first(), free.last()) else {
        return;
    };
    let (start, end) = (span(*first).0, span(*last).1);
    let lengths = free.iter().map(|(_, area)| span(*area).1 - span(*area).0);
    let gaps = (free.len().max(2) - 1) as f32;
    let gap = (end - start - lengths.sum::<f32>()) / gaps;
    let mut at = start;
    for (id, area) in free {
        let (from, to) = span(area);
        let delta = at - from;
        let (dx, dy) = match flow {
            Flow::Row => (delta, 0.0),
            Flow::Column => (0.0, delta),
        };
        shift(design, &[id], view, dx, dy);
        at += to - from + gap;
    }
}

/// Элементы вне групп, которые сейчас видны.
fn free(design: &Design, ids: &[String], areas: &Areas) -> Vec<(String, Area)> {
    let free = ids.iter().filter(|id| parent(design, id).is_none());
    free.filter_map(|id| Some((id.clone(), areas.get(id)?)))
        .collect()
}

/// Меняет слой элемента: первый в списке лежит выше всех.
pub fn raise(design: &mut Design, id: &str, layer: Layer) {
    let Some(from) = design.elements.iter().position(|element| element.id == id) else {
        return;
    };
    let last = design.elements.len() - 1;
    let to = match layer {
        Layer::Top => 0,
        Layer::Up => from.saturating_sub(1),
        Layer::Down => (from + 1).min(last),
        Layer::Bottom => last,
    };
    let element = design.elements.remove(from);
    design.elements.insert(to, element);
}
