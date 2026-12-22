//! Что происходит, пока зажата кнопка мыши.
//!
//! Каждый шаг считается от оформления, которое было в начале, поэтому ошибки
//! округления не накапливаются, а возврат мыши возвращает и элемент.

use editing::{Areas, Grip, Line, New, Side, View};
use project::Design;
use walter::Area;

use crate::swap::Sign;

pub type Point = (f32, f32);

/// С какого расстояния элемент прилипает и с какого мышь считается сдвинутой, в
/// точках экрана.
const REACH: f32 = 6.0;
const THRESHOLD: f32 = 3.0;
/// Меньше этого панель на холсте не сделать, в пикселях темы.
const MIN_PANEL: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Перетаскивание выделенных элементов. `pressed` — тот, на который нажали.
    Move {
        ids: Vec<String>,
        pressed: String,
    },
    Resize {
        id: String,
        grip: Grip,
    },
    /// Выделение рамкой.
    Marquee,
    /// Новый элемент из списка.
    Create(New),
    /// Иконка, которую несут на кнопку.
    Icon(Sign),
    /// Строки списка слоёв. Место для них называет сам список.
    Layer(Vec<String>),
    /// Край самой панели: меняется размер показа, а не проект.
    Panel(Grip),
}

/// Клавиши, зажатые во время перетаскивания.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    /// Shift: только по горизонтали или только по вертикали.
    pub straight: bool,
    /// Alt: не прилипать.
    pub free: bool,
    /// Ctrl: не входить в группы.
    pub loose: bool,
}

/// Чем закончился шаг.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Мышь ещё почти не сдвинулась.
    Still,
    Design(Design),
    Select(Vec<String>),
    Size(f32, f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub action: Action,
    /// Панель, какой она была в начале.
    pub design: Design,
    pub areas: Areas,
    pub view: View,
    /// Левый верхний угол панели и начало движения, в точках окна.
    pub origin: Point,
    pub start: Point,
    pub pointer: Point,
    /// Сколько точек экрана занимает пиксель темы.
    pub zoom: f32,
    pub moved: bool,
    /// Направляющие, к которым прилип элемент.
    pub lines: Vec<Line>,
    /// Группа, в которую ляжет элемент, и место в ней.
    pub home: Option<(String, usize)>,
}

impl Drag {
    /// Точка окна в пикселях темы от угла панели.
    pub fn inside(&self, (x, y): Point) -> Point {
        (
            (x - self.origin.0) / self.zoom,
            (y - self.origin.1) / self.zoom,
        )
    }

    /// Рамка выделения в пикселях темы.
    pub fn marquee(&self) -> Option<Area> {
        let is_shown = self.action == Action::Marquee && self.moved;
        let (a, b) = (self.inside(self.start), self.inside(self.pointer));
        is_shown.then_some(Area {
            left: a.0.min(b.0),
            top: a.1.min(b.1),
            right: a.0.max(b.0),
            bottom: a.1.max(b.1),
        })
    }

    pub fn step(&mut self, pointer: Point, keys: Keys) -> Outcome {
        self.pointer = pointer;
        let shift = (pointer.0 - self.start.0, pointer.1 - self.start.1);
        self.moved |= shift.0.abs().max(shift.1.abs()) >= THRESHOLD;
        if !self.moved {
            return Outcome::Still;
        }
        let mut delta = (shift.0 / self.zoom, shift.1 / self.zoom);
        if keys.straight {
            match delta.0.abs() >= delta.1.abs() {
                true => delta.1 = 0.0,
                false => delta.0 = 0.0,
            }
        }
        self.lines.clear();
        if matches!(self.action, Action::Layer(_)) {
            return Outcome::Still;
        }
        self.home = None;
        match self.action.clone() {
            Action::Move { ids, .. } => Outcome::Design(self.moving(&ids, delta, keys)),
            Action::Resize { id, grip } => Outcome::Design(self.resizing(&id, grip, delta, keys)),
            Action::Marquee => Outcome::Select(self.caught()),
            Action::Create(new) => {
                // Подложка всегда закрывает панель целиком.
                if !keys.loose && new != New::Fill {
                    self.home = self.spot(&[]);
                }
                Outcome::Still
            }
            Action::Icon(_) | Action::Layer(_) => Outcome::Still,
            Action::Panel(grip) => {
                let stretch = |side, length: f32, delta: f32| match side {
                    Side::End => (length + delta).round().max(MIN_PANEL),
                    Side::Start | Side::Middle => length,
                };
                Outcome::Size(
                    stretch(grip.x, self.view.width, delta.0),
                    stretch(grip.y, self.view.height, delta.1),
                )
            }
        }
    }

    /// Группа под указателем и место в ней.
    fn spot(&self, moving: &[String]) -> Option<(String, usize)> {
        let point = self.inside(self.pointer);
        editing::drop_spot(&self.design, &self.areas, point, moving)
    }

    fn moving(&mut self, ids: &[String], (dx, dy): Point, keys: Keys) -> Design {
        let mut design = self.design.clone();
        self.home = self.spot(ids).filter(|_| !keys.loose);
        if let Some((group, index)) = &self.home {
            editing::put(&mut design, ids, group, *index);
            return design;
        }
        let around = self.areas.around(ids.iter().map(String::as_str));
        let Some(around) = around else { return design };
        let stuck = self.stick(moved(around, dx, dy), Grip::MOVE, ids, keys);
        let (dx, dy) = (dx + stuck.0, dy + stuck.1);
        let mut free = Vec::new();
        for id in ids {
            match (editing::parent(&self.design, id), self.areas.get(id)) {
                (Some(_), Some(area)) => {
                    editing::take_out(&mut design, id, moved(area, dx, dy), &self.view);
                }
                (Some(_), None) => {}
                (None, _) => free.push(id.clone()),
            }
        }
        editing::shift(&mut design, &free, &self.view, dx, dy);
        design
    }

    fn resizing(&mut self, id: &str, grip: Grip, (dx, dy): Point, keys: Keys) -> Design {
        let mut design = self.design.clone();
        let mut delta = (dx, dy);
        let is_free = editing::parent(&self.design, id).is_none();
        // Внутри группы край сдвинет она, и прилипание показало бы неправду.
        if let Some(mut area) = self.areas.get(id).filter(|_| is_free) {
            match grip.x {
                Side::Start => area.left += dx,
                Side::End => area.right += dx,
                Side::Middle => {}
            }
            match grip.y {
                Side::Start => area.top += dy,
                Side::End => area.bottom += dy,
                Side::Middle => {}
            }
            let stuck = self.stick(area, grip, &[id.to_owned()], keys);
            delta = (dx + stuck.0, dy + stuck.1);
        }
        editing::resize(&mut design, id, grip, &self.view, delta.0, delta.1);
        design
    }

    /// На сколько сдвинуть место, чтобы оно прилипло к соседям.
    fn stick(&mut self, area: Area, grip: Grip, ids: &[String], keys: Keys) -> Point {
        if keys.free {
            return (0.0, 0.0);
        }
        // Группа, из которой вынимают элемент, и содержимое самого элемента
        // двигаются вместе с ним.
        let is_other = |id: &str| {
            let is_related =
                |known: &String| known == id || self.holds(known, id) || self.holds(id, known);
            !ids.iter().any(is_related)
        };
        let others = self.areas.iter().filter(|(id, _)| is_other(id));
        let others: Vec<Area> = others.map(|(_, area)| area).collect();
        let panel = (self.view.width, self.view.height);
        let snapped = editing::snap(area, grip, &others, panel, REACH / self.zoom);
        self.lines = snapped.lines;
        (snapped.dx, snapped.dy)
    }

    /// Лежит ли элемент внутри группы, хотя бы и глубоко.
    fn holds(&self, group: &str, id: &str) -> bool {
        ancestors(&self.design, id).any(|known| known == group)
    }

    /// Элементы, которых касается рамка. Подложки во всю панель не считаются:
    /// иначе рамка всегда захватывала бы и их.
    fn caught(&self) -> Vec<String> {
        let Some(frame) = self.marquee() else {
            return Vec::new();
        };
        let elements = self.design.elements.iter().rev();
        let caught = elements.filter(|element| {
            self.areas.get(&element.id).is_some_and(|area| {
                let touches = area.left < frame.right
                    && area.right > frame.left
                    && area.top < frame.bottom
                    && area.bottom > frame.top;
                touches && !covers(area, &self.view)
            })
        });
        caught.map(|element| element.id.clone()).collect()
    }
}

fn moved(area: Area, dx: f32, dy: f32) -> Area {
    Area {
        left: area.left + dx,
        top: area.top + dy,
        right: area.right + dx,
        bottom: area.bottom + dy,
    }
}

/// Закрывает ли место панель целиком.
pub fn covers(area: Area, view: &View) -> bool {
    fills(area, (view.width, view.height))
}

pub fn fills(area: Area, (width, height): (f32, f32)) -> bool {
    area.left <= 0.0 && area.top <= 0.0 && area.right >= width && area.bottom >= height
}

/// Группы, в которых лежит элемент, от ближней к дальней.
pub fn ancestors<'a>(design: &'a Design, id: &str) -> impl Iterator<Item = &'a str> {
    let first = editing::parent(design, id);
    let above = std::iter::successors(first, |group| editing::parent(design, &group.id));
    // Проверка проекта не допускает петель, но окно не должно в них зависать.
    above
        .take(design.groups.len())
        .map(|group| group.id.as_str())
}

#[cfg(test)]
mod tests {
    use catalog::{Panel, Property};
    use preview::{Board, State};
    use project::{Project, Scale, Value};

    use super::*;

    const BACKDROP: &str = "custom.fill1";

    /// Перетаскивание на панели трека из шаблона при двойном увеличении.
    fn drag(action: Action) -> Drag {
        let mut project = Project::starter();
        // Подложка закрывает панель целиком: рамка её не ловит.
        let design = project.panels.get_mut(&Panel::Track).unwrap();
        assert_eq!(
            editing::add(design, Panel::Track, New::Fill, None),
            BACKDROP
        );
        let design = design.clone();
        let board = Board::new(&project, Panel::Track, None, Scale::Normal).unwrap();
        let pieces = board.arrange(&State::new(320.0, 72.0));
        let places = pieces.into_iter().map(|piece| (piece.id, piece.area));
        Drag {
            action,
            areas: Areas::new(&design, places),
            design,
            view: View {
                width: 320.0,
                height: 72.0,
                ..View::default()
            },
            origin: (100.0, 50.0),
            start: (0.0, 0.0),
            pointer: (0.0, 0.0),
            zoom: 2.0,
            moved: false,
            lines: Vec::new(),
            home: None,
        }
    }

    /// Начинает движение с середины элемента.
    fn from_middle(id: &str, action: Action) -> Drag {
        let mut drag = drag(action);
        let area = drag.areas.get(id).unwrap();
        let middle = (area.left + area.right, area.top + area.bottom);
        drag.start = (drag.origin.0 + middle.0, drag.origin.1 + middle.1);
        drag
    }

    fn moving(id: &str) -> Action {
        Action::Move {
            ids: vec![id.into()],
            pressed: id.into(),
        }
    }

    fn design(outcome: Outcome) -> Design {
        match outcome {
            Outcome::Design(design) => design,
            other => panic!("оформление не изменилось: {other:?}"),
        }
    }

    fn number(design: &Design, id: &str, property: Property) -> f32 {
        let style = editing::style(design, id).unwrap();
        match editing::read(style, &View::default(), property) {
            Some(Value::Number(number)) => number,
            other => panic!("{id} {property:?}: {other:?}"),
        }
    }

    const FREE: Keys = Keys {
        straight: false,
        free: true,
        loose: true,
    };

    #[test]
    fn a_click_is_not_a_drag() {
        let mut drag = from_middle("mute", moving("mute"));
        let (x, y) = drag.start;
        let outcome = drag.step((x + 2.0, y - 1.0), Keys::default());
        assert_eq!(outcome, Outcome::Still);
        assert!(!drag.moved);
    }

    #[test]
    fn an_item_changes_its_place_in_the_row() {
        let mut drag = from_middle("mute", moving("mute"));
        let solo = drag.areas.get("solo").unwrap();
        let (x, y) = drag.start;
        let past_solo = drag.origin.0 + solo.right * drag.zoom;
        let changed = design(drag.step((past_solo, y), Keys::default()));
        let row = editing::parent(&changed, "mute").unwrap();
        assert_eq!(drag.home.as_ref().map(|(id, _)| id), Some(&row.id));
        let at = |id: &str| row.items.iter().position(|item| item == id);
        assert_eq!(at("mute"), at("solo").map(|index| index + 1));
        // Мышь вернулась — вернулось и всё остальное.
        let back = design(drag.step((x, y), Keys::default()));
        assert_eq!(back, drag.design);
    }

    #[test]
    fn an_item_leaves_the_row_with_ctrl() {
        let mut drag = from_middle("mute", moving("mute"));
        let (x, y) = drag.start;
        let changed = design(drag.step((x + 20.0, y + 6.0), FREE));
        assert!(editing::parent(&changed, "mute").is_none());
        let was = drag.areas.get("mute").unwrap();
        assert_eq!(number(&changed, "mute", Property::X), was.left + 10.0);
        assert_eq!(number(&changed, "mute", Property::Y), was.top + 3.0);
    }

    #[test]
    fn free_items_stick_and_keep_the_line() {
        let mut drag = from_middle("meter", moving("meter"));
        let (x, y) = drag.start;
        // Индикатор стоит на 302…316, край панели — 320.
        let changed = design(drag.step((x + 6.0, y), Keys::default()));
        assert_eq!(number(&changed, "meter", Property::X), 306.0);
        assert!(drag.lines.iter().any(|line| line.at == 320.0));
        let straight = Keys {
            straight: true,
            ..FREE
        };
        let changed = design(drag.step((x + 40.0, y + 9.0), straight));
        assert_eq!(
            number(&changed, "meter", Property::Y),
            3.0,
            "Shift держит линию"
        );
    }

    #[test]
    fn the_opposite_side_stays_while_resizing() {
        let grip = Grip::new(Side::Start, Side::Middle);
        let id = "meter".to_owned();
        let mut drag = from_middle("meter", Action::Resize { id, grip });
        let (x, y) = drag.start;
        let changed = design(drag.step((x - 20.0, y), FREE));
        assert_eq!(number(&changed, "meter", Property::Width), 24.0);
        assert_eq!(number(&changed, "meter", Property::X), 292.0);
    }

    #[test]
    fn a_new_item_sees_the_group_under_the_pointer() {
        let mut drag = from_middle("mute", Action::Create(New::Button));
        let (x, y) = drag.start;
        drag.start = (0.0, 0.0);
        assert_eq!(drag.step((x, y), Keys::default()), Outcome::Still);
        let row = editing::parent(&drag.design, "mute").unwrap().id.clone();
        assert_eq!(drag.home.take().map(|(id, _)| id), Some(row));
        drag.step((x, y), FREE);
        assert_eq!(drag.home, None, "Ctrl не пускает в группу");
        drag.action = Action::Create(New::Fill);
        drag.step((x, y), Keys::default());
        assert_eq!(drag.home, None);
    }

    #[test]
    fn marquee_and_panel_edges() {
        let mut frame = drag(Action::Marquee);
        let meter = frame.areas.get("meter").unwrap();
        let screen = |x: f32, y: f32| (100.0 + x * 2.0, 50.0 + y * 2.0);
        frame.start = screen(meter.left + 1.0, 71.5);
        let up = screen(meter.right, meter.top + 10.0);
        let Outcome::Select(caught) = frame.step(up, Keys::default()) else {
            panic!("рамка ничего не выделила");
        };
        assert!(caught.contains(&"meter".to_owned()));
        assert!(!caught.contains(&BACKDROP.to_owned()));

        let mut edge = drag(Action::Panel(Grip::new(Side::End, Side::Middle)));
        let size = edge.step((40.0, 30.0), Keys::default());
        assert_eq!(size, Outcome::Size(340.0, 72.0));
    }
}
