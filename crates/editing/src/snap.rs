//! Прилипание к краям и серединам соседей и панели.

use walter::Area;

use crate::arrange::Edge;
use crate::place::{Grip, Side};

/// Направляющая: к чему прилип элемент.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub edge: Edge,
    pub at: f32,
    /// Отрезок поперёк направления: от начала до конца соседа.
    pub from: f32,
    pub to: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapped {
    /// На сколько сдвинуть элемент или его край.
    pub dx: f32,
    pub dy: f32,
    pub lines: Vec<Line>,
}

/// Расстояние, которого человек не заметит.
const SAME: f32 = 0.01;

/// `moving` — место, куда элемент попал бы без прилипания, `reach` — с какого
/// расстояния он прилипает.
pub fn snap(moving: Area, grip: Grip, others: &[Area], panel: (f32, f32), reach: f32) -> Snapped {
    let whole = Area {
        left: 0.0,
        top: 0.0,
        right: panel.0,
        bottom: panel.1,
    };
    let targets: Vec<Area> = others.iter().copied().chain([whole]).collect();
    let mut snapped = Snapped::default();
    for (edges, side) in [
        ([Edge::Left, Edge::CenterX, Edge::Right], grip.x),
        ([Edge::Top, Edge::CenterY, Edge::Bottom], grip.y),
    ] {
        let own: Vec<f32> = match side {
            _ if grip == Grip::MOVE => edges.map(|edge| edge.of(moving)).to_vec(),
            Side::Start => vec![edges[0].of(moving)],
            Side::End => vec![edges[2].of(moving)],
            Side::Middle => continue,
        };
        let lines = targets.iter().flat_map(|target| {
            edges.map(|edge| {
                let (from, to) = match edge.is_vertical_line() {
                    true => (target.top, target.bottom),
                    false => (target.left, target.right),
                };
                let at = edge.of(*target);
                Line { edge, at, from, to }
            })
        });
        let lines: Vec<Line> = lines.collect();
        let distances = own
            .iter()
            .flat_map(|own| lines.iter().map(move |line| line.at - own));
        let nearest = distances.min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let Some(delta) = nearest.filter(|delta| delta.abs() <= reach) else {
            continue;
        };
        match edges[0] {
            Edge::Left => snapped.dx = delta,
            _ => snapped.dy = delta,
        }
        let touches = |line: &Line| own.iter().any(|own| (own + delta - line.at).abs() < SAME);
        snapped.lines.extend(lines.into_iter().filter(touches));
    }
    snapped
}
