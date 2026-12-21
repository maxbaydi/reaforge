//! Что нарисовано на холсте: собранные панели, картинки и места элементов.
//!
//! Всё это выводится из проекта и сцены и пересчитывается, только когда изменилось
//! то, от чего оно зависит.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use art::{ArtError, Plan, Slot};
use catalog::Panel;
use dioxus::prelude::*;
use editing::{Areas, View};
use preview::{Boards, Gallery, Piece, State};
use project::{Problem, Project, Scale};

use crate::document::Document;
use crate::drag::Drag;
use crate::stage::{Page, Stage};

/// Собранные панели холста или причины, по которым тема не собирается.
pub type Built = Result<Boards, Vec<Problem>>;

/// Что нужно собрать и нарисовать для холста.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Whole,
    Panel(Panel),
    /// Кнопки и цвета окон.
    Windows,
}

#[derive(Clone, Debug, PartialEq)]
struct Parts {
    shown: Shown,
    /// Открытая панель: макет выбран для неё.
    panel: Panel,
    layout: Option<String>,
    scale: Scale,
}

/// Нарисованные картинки и всё, от чего они зависят.
struct Drawn {
    shown: Shown,
    scale: Scale,
    plan: Plan,
    gallery: Result<Gallery, ArtError>,
}

/// Состояние панели на холсте вместе с шириной, которую задаёт сама тема.
fn state_of(stage: &Stage, boards: &Built, panel: Panel, example: usize) -> State {
    let mut state = stage.state_of(panel, example);
    let boards = boards.as_ref().ok();
    if let Some(board) = boards.and_then(|boards| boards.get(panel))
        && matches!(panel, Panel::Mixer | Panel::MasterMixer)
    {
        state.width = board.base_size(&state).0;
    }
    state
}

/// Панель на холсте: её состояние и видимые элементы.
pub fn arrange(stage: &Stage, boards: &Built, panel: Panel, example: usize) -> (State, Vec<Piece>) {
    let state = state_of(stage, boards, panel, example);
    let board = boards.as_ref().ok().and_then(|boards| boards.get(panel));
    let pieces = board.map_or_else(Vec::new, |board| board.arrange(&state));
    (state, pieces)
}

/// Место в пикселях темы вместо пикселей экрана.
pub fn unscaled(area: walter::Area, factor: f32) -> walter::Area {
    walter::Area {
        left: area.left / factor,
        top: area.top / factor,
        right: area.right / factor,
        bottom: area.bottom / factor,
    }
}

/// Нарисованные картинки панели, а без неё — всего, что вне панелей.
pub fn own_slots(gallery: &Gallery, project: &Project, panel: Option<Panel>) -> Vec<Slot> {
    let images = art::images(project, panel);
    let slots = gallery.slots().iter();
    let own = slots.filter(|slot| images.contains(&slot.image));
    own.cloned().collect()
}

/// Всё, что выводится из проекта для показа.
pub struct Scene {
    pub boards: Memo<Built>,
    pub gallery: Memo<Result<Gallery, ArtError>>,
    pub slots: Memo<Vec<Slot>>,
    pub view: Memo<View>,
    pub pieces: Memo<Vec<Piece>>,
    pub areas: Memo<Areas>,
}

pub fn use_scene(
    document: Signal<Document>,
    stage: Signal<Stage>,
    drag: Signal<Option<Drag>>,
) -> Scene {
    let is_dragging = use_memo(move || drag.read().is_some());
    let parts = use_memo(move || {
        let stage = stage.read();
        Parts {
            shown: match (stage.whole, stage.page) {
                (true, _) => Shown::Whole,
                (false, Page::Panel) => Shown::Panel(stage.panel),
                (false, Page::Buttons | Page::Colors) => Shown::Windows,
            },
            panel: stage.panel,
            layout: stage.layout.clone(),
            scale: stage.scale,
        }
    });
    let page = use_memo(move || stage.read().page);
    let built: Rc<RefCell<Boards>> = use_hook(Rc::default);
    let boards = use_memo(move || {
        let parts = parts.read();
        let panels = match parts.shown {
            Shown::Whole => &Panel::ALL[..],
            Shown::Panel(_) | Shown::Windows => std::slice::from_ref(&parts.panel),
        };
        let layout = |panel| parts.layout.as_deref().filter(|_| panel == parts.panel);
        let document = document.read();
        let mut built = built.borrow_mut();
        *built = built.renew(document.project(), panels, layout, parts.scale)?;
        Ok(built.clone())
    });
    let drawn: Rc<RefCell<Option<Drawn>>> = use_hook(Rc::default);
    let gallery = use_memo(move || {
        let parts = parts.read();
        let (shown, scale) = (parts.shown, parts.scale);
        let document = document.read();
        let plan = match shown {
            Shown::Whole => Plan::new(document.project()),
            Shown::Panel(panel) => Plan::for_panel(document.project(), panel),
            Shown::Windows => Plan::for_windows(document.project()),
        };
        let mut drawn = drawn.borrow_mut();
        let known = drawn.as_ref();
        let known = known.filter(|known| (known.shown, known.scale) == (shown, scale));
        // Пока размер тянут мышью, окно растягивает готовые картинки.
        if let Some(known) = known
            && (is_dragging() || known.plan == plan)
        {
            return known.gallery.clone();
        }
        let gallery = Gallery::new(&plan, scale);
        *drawn = Some(Drawn {
            shown,
            scale,
            plan,
            gallery: gallery.clone(),
        });
        gallery
    });
    let slots = use_memo(move || {
        let panel = (page() == Page::Panel).then(|| parts.read().panel);
        match gallery.read().as_ref() {
            Ok(gallery) => own_slots(gallery, document.read().project(), panel),
            Err(_) => Vec::new(),
        }
    });
    let view = use_memo(move || {
        let stage = stage.read();
        let state = state_of(&stage, &boards.read(), stage.panel, stage.example);
        let document = document.read();
        let known = document.project().parameters.iter();
        let mut parameters: BTreeMap<String, i32> = known
            .map(|parameter| (parameter.id.clone(), parameter.default))
            .collect();
        parameters.extend(state.parameters);
        View {
            layout: stage.layout.clone(),
            width: state.width,
            height: state.height,
            flags: state.flags,
            parameters,
        }
    });
    let pieces = use_memo(move || {
        let stage = stage.read();
        arrange(&stage, &boards.read(), stage.panel, stage.example).1
    });
    let areas = use_memo(move || {
        let factor = stage.read().scale.factor();
        let pieces = pieces.read();
        let places = pieces.iter();
        let places = places.map(|piece| (piece.id.clone(), unscaled(piece.area, factor)));
        let document = document.read();
        let design = document.project().panels.get(&parts.read().panel);
        design.map_or_else(Areas::default, |design| Areas::new(design, places))
    });
    Scene {
        boards,
        gallery,
        slots,
        view,
        pieces,
        areas,
    }
}
