//! Перемещение и изменение размера.

use catalog::Property;
use project::{Design, Flow, Style, Value};
use walter::Area;

use crate::groups::{parent, within};
use crate::style::{Target, number, read, style, style_mut, write};
use crate::view::View;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Start,
    Middle,
    End,
}

/// За что тянут элемент: край, угол или весь элемент.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grip {
    pub x: Side,
    pub y: Side,
}

impl Grip {
    /// Середина: элемент едет целиком.
    pub const MOVE: Self = Self::new(Side::Middle, Side::Middle);

    /// Углы и середины сторон.
    pub const HANDLES: [Self; 8] = [
        Self::new(Side::Start, Side::Start),
        Self::new(Side::Middle, Side::Start),
        Self::new(Side::End, Side::Start),
        Self::new(Side::End, Side::Middle),
        Self::new(Side::End, Side::End),
        Self::new(Side::Middle, Side::End),
        Self::new(Side::Start, Side::End),
        Self::new(Side::Start, Side::Middle),
    ];

    pub const fn new(x: Side, y: Side) -> Self {
        Self { x, y }
    }
}

/// К чему элемент прижат вдоль стороны панели, когда она меняет размер.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Start,
    Middle,
    End,
    /// Растягивается вместе с панелью.
    Both,
}

impl Hold {
    pub const ALL: [Self; 4] = [Self::Start, Self::Middle, Self::End, Self::Both];

    /// Какую часть прироста панели проходят начало и конец элемента.
    fn shares(self) -> (f32, f32) {
        match self {
            Self::Start => (0.0, 0.0),
            Self::Middle => (0.5, 0.5),
            Self::End => (1.0, 1.0),
            Self::Both => (0.0, 1.0),
        }
    }
}

/// Меньше элемент не сделать: пустой REAPER не покажет.
const MIN_SIDE: f32 = 1.0;

/// Сдвигает элементы и группы. Содержимое выбранной группы едет вместе с ней.
pub fn shift(design: &mut Design, ids: &[String], view: &View, dx: f32, dy: f32) {
    let moved: Vec<&String> = ids.iter().filter(|id| !within(design, id, ids)).collect();
    for id in moved {
        let Some(style) = style_mut(design, id) else {
            continue;
        };
        for (property, delta) in [(Property::X, dx), (Property::Y, dy)] {
            if delta != 0.0 {
                let value = (number(style, view, property) + delta).round();
                write(style, view, Target::Visible, property, Value::Number(value));
            }
        }
    }
}

/// Тянет край или угол. Противоположный край остаётся на месте.
pub fn resize(design: &mut Design, id: &str, grip: Grip, view: &View, dx: f32, dy: f32) {
    let is_free = parent(design, id).is_none();
    let (width_is_free, height_is_free) = resizable(design, id, view);
    let Some(style) = style_mut(design, id) else {
        return;
    };
    for (side, delta, start, length, allowed) in [
        (grip.x, dx, Property::X, Property::Width, width_is_free),
        (grip.y, dy, Property::Y, Property::Height, height_is_free),
    ] {
        let growth = match side {
            Side::Start => -delta,
            Side::Middle => continue,
            Side::End => delta,
        };
        if !allowed {
            continue;
        }
        let old = number(style, view, length);
        let new = (old + growth).round().max(MIN_SIDE);
        write(style, view, Target::Visible, length, Value::Number(new));
        // Внутри группы место выделяет она: край сдвинется сам.
        if side == Side::Start && is_free {
            let value = number(style, view, start) + old - new;
            write(style, view, Target::Visible, start, Value::Number(value));
        }
    }
}

/// Можно ли менять ширину и высоту: растянутому элементу их задаёт группа.
pub fn resizable(design: &Design, id: &str, view: &View) -> (bool, bool) {
    let Some(style) = style(design, id) else {
        return (false, false);
    };
    let Some(group) = parent(design, id) else {
        return (true, true);
    };
    let grows = number(style, view, Property::Grow) > 0.0;
    let stretches = read(style, view, Property::Stretch) == Some(Value::Flag(true));
    match group.flow {
        Flow::Row => (!grows, !stretches),
        Flow::Column => (!stretches, !grows),
    }
}

/// Свойства вдоль одной стороны панели.
struct Sides {
    start: Property,
    length: Property,
    /// Привязка начала и конца.
    anchors: (Property, Property),
}

const HORIZONTAL: Sides = Sides {
    start: Property::X,
    length: Property::Width,
    anchors: (Property::AnchorLeft, Property::AnchorRight),
};
const VERTICAL: Sides = Sides {
    start: Property::Y,
    length: Property::Height,
    anchors: (Property::AnchorTop, Property::AnchorBottom),
};

impl Sides {
    fn along(flow: Flow) -> Self {
        match flow {
            Flow::Row => HORIZONTAL,
            Flow::Column => VERTICAL,
        }
    }

    fn shares(&self, style: &Style, view: &View) -> (f32, f32) {
        let share = |anchor| number(style, view, anchor);
        (share(self.anchors.0), share(self.anchors.1))
    }
}

/// К чему элемент прижат вдоль стороны. `None` — сочетание, которого нет в
/// списке: такое пишут числами.
pub fn hold(design: &Design, id: &str, view: &View, flow: Flow) -> Option<Hold> {
    let shares = Sides::along(flow).shares(style(design, id)?, view);
    Hold::ALL.into_iter().find(|hold| hold.shares() == shares)
}

/// Меняет привязку, оставляя элемент там, где он сейчас виден.
pub fn attach(design: &mut Design, id: &str, area: Area, view: &View, flow: Flow, hold: Hold) {
    let sides = Sides::along(flow);
    let (from, to, panel) = match flow {
        Flow::Row => (area.left, area.right, view.width),
        Flow::Column => (area.top, area.bottom, view.height),
    };
    // Место в проекте записано для базового размера панели.
    let growth = panel - number(&design.style, view, sides.length);
    let Some(style) = style_mut(design, id) else {
        return;
    };
    let shares = hold.shares();
    let start = (from - growth * shares.0).round();
    let end = (to - growth * shares.1).round();
    for (property, value) in [
        (sides.start, start),
        (sides.length, (end - start).max(MIN_SIDE)),
        (sides.anchors.0, shares.0),
        (sides.anchors.1, shares.1),
    ] {
        let value = Value::Number(value);
        write(style, view, Target::Visible, property, value);
    }
}
