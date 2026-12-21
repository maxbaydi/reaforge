//! Работа мышью на панели: выделение, перетаскивание, рамка.

use dioxus::prelude::*;

use crate::drag::{Action, Drag, Keys, Outcome, Point, ancestors, covers};
use crate::editor::Editor;

impl Editor {
    /// Сколько точек экрана занимает пиксель темы.
    fn zoom(&self) -> f32 {
        let stage = self.stage.peek();
        f32::from(stage.zoom) * stage.scale.factor()
    }

    /// Элемент под точкой панели: верхний из тех, что не закрывают её целиком.
    fn hit(&self, (x, y): Point) -> Option<String> {
        let (areas, view) = (self.areas.peek(), self.view.peek());
        let pieces = self.pieces.peek();
        let mut from_top = pieces.iter().rev();
        let hit = from_top.find(|piece| {
            areas.get(&piece.id).is_some_and(|area| {
                let is_inside =
                    (area.left..area.right).contains(&x) && (area.top..area.bottom).contains(&y);
                is_inside && !covers(area, &view)
            })
        });
        hit.map(|piece| piece.id.clone())
    }

    /// Место панели в окне.
    async fn origin(self) -> Option<Point> {
        let frame = self.frame.peek().clone()?;
        let place = frame.get_client_rect().await.ok()?;
        Some((place.origin.x as f32, place.origin.y as f32))
    }

    fn begin(mut self, action: Action, origin: Point, start: Point) {
        let drag = Drag {
            action,
            design: self.current(),
            areas: self.areas.peek().clone(),
            view: self.view.peek().clone(),
            origin,
            start,
            pointer: start,
            zoom: self.zoom(),
            moved: false,
            lines: Vec::new(),
            home: None,
        };
        self.finish();
        self.drag.set(Some(drag));
    }

    /// Нажатие на панель: выделяет элемент и начинает его перетаскивать.
    pub fn press(mut self, start: Point, adds: bool) {
        self.pressed.set(true);
        spawn(async move {
            let Some(origin) = self.origin().await else {
                return;
            };
            let zoom = self.zoom();
            let point = ((start.0 - origin.0) / zoom, (start.1 - origin.1) / zoom);
            let mut ids = self.selection.peek().clone();
            let Some(pressed) = self.hit(point) else {
                if !adds {
                    self.select(Vec::new());
                }
                if *self.pressed.peek() {
                    self.begin(Action::Marquee, origin, start);
                }
                return;
            };
            if adds {
                match ids.iter().position(|id| *id == pressed) {
                    Some(at) => drop(ids.remove(at)),
                    None => ids.push(pressed),
                }
                self.select(ids);
                return;
            }
            // Нажатие на уже выделенное двигает всё выделение.
            let design = self.current();
            let is_selected = std::iter::once(pressed.as_str())
                .chain(ancestors(&design, &pressed))
                .any(|id| ids.iter().any(|known| known == id));
            // Быстрый щелчок: кнопку уже отпустили, и перетаскивать нечего.
            let is_held = *self.pressed.peek();
            if !is_selected || !is_held {
                ids = vec![pressed.clone()];
                self.select(ids.clone());
            }
            if is_held {
                self.begin(Action::Move { ids, pressed }, origin, start);
            }
        });
    }

    /// Начинает действие, которое не зависит от элемента под указателем.
    pub fn grab(mut self, action: Action, start: Point) {
        self.pressed.set(true);
        spawn(async move {
            let origin = self.origin().await.unwrap_or(start);
            if *self.pressed.peek() {
                self.begin(action, origin, start);
            }
        });
    }

    pub fn drag_to(mut self, pointer: Point, keys: Keys) {
        let outcome = match self.drag.write().as_mut() {
            Some(drag) => drag.step(pointer, keys),
            None => return,
        };
        match outcome {
            Outcome::Still => {}
            Outcome::Design(next) => self.continue_design("drag", |design| *design = next),
            Outcome::Select(ids) => {
                if *self.selection.peek() != ids {
                    self.select(ids);
                }
            }
            Outcome::Size(width, height) => self.stage.write().resize(width, height),
        }
    }

    /// Заканчивает перетаскивание, если оно было: без него незачем и оповещать
    /// окно об изменении.
    fn take_drag(mut self) -> Option<Drag> {
        self.drag.peek().as_ref()?;
        self.drag.write().take()
    }

    /// Кнопку мыши отпустили.
    pub fn release(mut self) {
        self.pressed.set(false);
        let Some(drag) = self.take_drag() else {
            return;
        };
        self.finish();
        match drag.action {
            // Щелчок по одному из выделенных оставляет только его.
            Action::Move { pressed, .. } if !drag.moved => self.select(vec![pressed]),
            Action::Create(new) => {
                let (x, y) = drag.inside(drag.pointer);
                let is_inside =
                    (0.0..drag.view.width).contains(&x) && (0.0..drag.view.height).contains(&y);
                // Без движения это щелчок, его обрабатывает сам список.
                if drag.moved && is_inside {
                    self.create(new, Some((x, y)), drag.home);
                }
            }
            _ => {}
        }
    }

    /// Бросает начатое перетаскивание и возвращает всё как было.
    pub fn cancel(mut self) {
        self.pressed.set(false);
        if let Some(drag) = self.take_drag() {
            self.continue_design("drag", |design| *design = drag.design);
            self.finish();
        }
    }
}
