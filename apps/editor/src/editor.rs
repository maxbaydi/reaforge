//! Общее состояние окна: проект, показ, выделение и действия над ними.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use art::{ArtError, Plan};
use catalog::Panel;
use dioxus::prelude::*;
use editing::{Areas, New, View};
use library::Item;
use preview::{Board, Gallery, Piece};
use project::{Area, Design, Flow, Palette, Problem, Project, Scale};
use theme_io::Font;

use crate::document::Document;
use crate::drag::{Drag, Point, ancestors, covers};
use crate::files::Question;
use crate::settings;
use crate::stage::{Page, Stage};

/// Сигналы копируются, поэтому состояние доступно в любом обработчике.
#[derive(Clone, Copy, PartialEq)]
pub struct Editor {
    pub document: Signal<Document>,
    pub stage: Signal<Stage>,
    /// Имена выделенных элементов и групп показанной панели.
    pub selection: Signal<Vec<String>>,
    /// Правило, значения которого показывает и меняет инспектор.
    pub rule: Signal<Option<usize>>,
    pub drag: Signal<Option<Drag>>,
    /// Кнопка мыши ещё зажата. Место панели узнаётся не сразу, и к этому времени
    /// кнопку могли отпустить.
    pub pressed: Signal<bool>,
    /// Панель на холсте.
    pub frame: Signal<Option<Rc<MountedData>>>,
    pub board: Memo<Result<Compiled, Vec<Problem>>>,
    pub gallery: Memo<Result<Gallery, ArtError>>,
    pub view: Memo<View>,
    pub pieces: Memo<Vec<Piece>>,
    pub areas: Memo<Areas>,
    pub palette: Memo<Palette>,
    pub fonts: Memo<Vec<Font>>,
    /// Сообщение в верхней строке.
    pub notice: Signal<Option<Notice>>,
    pub question: Signal<Option<Question>>,
    /// Вкладка правой колонки.
    pub tab: Signal<Tab>,
    /// Картинка, которую меняет вкладка «Вид». `None` — все состояния сразу.
    pub picture: Signal<Option<String>>,
    /// Заготовки библиотеки.
    pub library: Signal<Vec<Item>>,
    /// Что показано в списке цветов окон.
    pub search: Signal<Search>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Properties,
    Look,
    Theme,
    Show,
}

/// Отбор цветов окон.
#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub area: Area,
    /// Пока текст есть, ищутся цвета всех областей.
    pub text: String,
    /// Ключ, выбранный на образце.
    pub key: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    Info(String),
    Failure(String),
}

/// Собранная панель. Сравнивается по указателю: новая сборка — новое значение.
#[derive(Clone)]
pub struct Compiled(pub Rc<Board>);

impl PartialEq for Compiled {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Нарисованные картинки и всё, от чего они зависят.
struct Drawn {
    page: Page,
    panel: Panel,
    scale: Scale,
    plan: Plan,
    gallery: Result<Gallery, ArtError>,
}

pub fn use_editor(open: impl FnOnce() -> Document) -> Editor {
    let document = use_signal(open);
    let stage = use_signal(|| Stage::new(document.peek().project()));
    let drag: Signal<Option<Drag>> = use_signal(|| None);
    let is_dragging = use_memo(move || drag.read().is_some());
    let shown = use_memo(move || {
        let stage = stage.read();
        (stage.panel, stage.layout.clone(), stage.scale)
    });
    let page = use_memo(move || stage.read().page);
    let board: Memo<Result<Compiled, Vec<Problem>>> = use_memo(move || {
        let (panel, layout, scale) = shown();
        let document = document.read();
        let board = Board::new(document.project(), panel, layout.as_deref(), scale)?;
        Ok(Compiled(Rc::new(board)))
    });
    let drawn: Rc<RefCell<Option<Drawn>>> = use_hook(Rc::default);
    let gallery = use_memo(move || {
        let (panel, _, scale) = shown();
        let page = page();
        let document = document.read();
        let plan = match page {
            Page::Buttons => Plan::for_windows(document.project()),
            Page::Panel | Page::Colors => Plan::for_panel(document.project(), panel),
        };
        let mut drawn = drawn.borrow_mut();
        let known = drawn
            .as_ref()
            .filter(|known| (known.page, known.panel, known.scale) == (page, panel, scale));
        // Пока размер тянут мышью, окно растягивает готовые картинки.
        if let Some(known) = known
            && (is_dragging() || known.plan == plan)
        {
            return known.gallery.clone();
        }
        let gallery = Gallery::new(&plan, scale);
        *drawn = Some(Drawn {
            page,
            panel,
            scale,
            plan,
            gallery: gallery.clone(),
        });
        gallery
    });
    let view = use_memo(move || {
        let stage = stage.read();
        let mut state = stage.state().clone();
        if stage.limits().width.is_none()
            && let Ok(Compiled(board)) = board.read().as_ref()
        {
            // Ширину полосы микшера задаёт тема, REAPER её не меняет.
            state.width = board.base_size(&state).0;
        }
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
        let mut state = stage.read().state().clone();
        state.width = view.read().width;
        match board.read().as_ref() {
            Ok(Compiled(board)) => board.arrange(&state),
            Err(_) => Vec::new(),
        }
    });
    let areas = use_memo(move || {
        let factor = stage.read().scale.factor();
        let pieces = pieces.read();
        let places = pieces.iter().map(|piece| {
            let mut area = piece.area;
            for side in [
                &mut area.left,
                &mut area.top,
                &mut area.right,
                &mut area.bottom,
            ] {
                *side /= factor;
            }
            (piece.id.clone(), area)
        });
        let document = document.read();
        let design = document.project().panels.get(&shown.read().0);
        design.map_or_else(Areas::default, |design| Areas::new(design, places))
    });
    let editor = Editor {
        document,
        stage,
        selection: use_signal(Vec::new),
        rule: use_signal(|| None),
        drag,
        pressed: use_signal(|| false),
        frame: use_signal(|| None),
        board,
        gallery,
        view,
        pieces,
        areas,
        palette: use_memo(move || document.read().project().palette.clone()),
        fonts: use_memo(move || document.read().project().fonts.clone()),
        notice: use_signal(|| None),
        question: use_signal(|| None),
        tab: use_signal(|| Tab::Properties),
        picture: use_signal(|| None),
        library: use_signal(|| settings::library().items()),
        search: use_signal(|| Search {
            area: Area::Windows,
            text: String::new(),
            key: None,
        }),
    };
    use_context_provider(|| editor)
}

/// Состояние окна: и для компонентов, и для обработчиков событий.
pub fn editor() -> Editor {
    consume_context()
}

impl Editor {
    pub fn panel(&self) -> Panel {
        self.stage.read().panel
    }

    pub fn design(&self) -> Design {
        self.document.read().design(self.panel())
    }

    /// Оформление панели для обработчиков: без подписки на изменения.
    pub fn current(&self) -> Design {
        self.document.peek().design(self.stage.peek().panel)
    }

    /// Открывает другой проект.
    pub fn replace(mut self, document: Document) {
        self.document.set(document);
        self.restart();
    }

    /// Показывает проект с начала: прежние размеры и выделение не подходят.
    pub fn restart(mut self) {
        let stage = Stage::new(self.document.peek().project());
        self.stage.set(stage);
        self.select(Vec::new());
    }

    pub fn rename(mut self, name: String) {
        self.document
            .write()
            .edit("name", |project| project.name = name);
    }

    pub fn show(mut self, panel: Panel) {
        self.stage.write().show(panel);
        self.select(Vec::new());
    }

    /// Открывает страницу, на которой нет панели.
    pub fn open_page(mut self, page: Page) {
        self.stage.write().page = page;
        self.select(Vec::new());
        self.tab.set(match page {
            Page::Buttons => Tab::Look,
            _ => Tab::Properties,
        });
    }

    pub fn select(mut self, ids: Vec<String>) {
        self.rule.set(None);
        self.picture.set(None);
        self.selection.set(ids);
    }

    /// Правка проекта отдельным шагом отмены.
    pub fn change(mut self, change: impl FnOnce(&mut Project)) {
        self.document.write().apply(change);
    }

    /// Правка показанной панели отдельным шагом отмены.
    pub fn change_design(self, change: impl FnOnce(&mut Design)) {
        let panel = self.stage.peek().panel;
        self.change(|project| change(project.panels.entry(panel).or_default()));
    }

    /// Правка, которая продолжается, пока не вызван [`finish`](Self::finish):
    /// перетаскивание, ввод числа, выбор цвета.
    pub fn continue_design(mut self, action: &str, change: impl FnOnce(&mut Design)) {
        let panel = self.stage.peek().panel;
        let edit = |project: &mut Project| change(project.panels.entry(panel).or_default());
        self.document.write().edit(action, edit);
    }

    /// То же для правок, общих для всей темы.
    pub fn continue_theme(mut self, action: &str, change: impl FnOnce(&mut Project)) {
        self.document.write().edit(action, change);
    }

    pub fn finish(mut self) {
        self.document.write().finish();
    }

    pub fn undo(mut self) {
        self.document.write().undo();
        self.forget_missing();
    }

    pub fn redo(mut self) {
        self.document.write().redo();
        self.forget_missing();
    }

    /// Снимает выделение с того, чего на панели больше нет.
    pub fn forget_missing(mut self) {
        if self.stage.peek().page != Page::Panel {
            return;
        }
        let design = self.current();
        let old = self.selection.peek().clone();
        let exists = |id: &String| editing::style(&design, id).is_some();
        let left: Vec<String> = old.iter().filter(|id| exists(id)).cloned().collect();
        self.rule.set(None);
        if left != old {
            self.selection.set(left);
        }
        let layout = self.stage.peek().layout.clone();
        if layout.is_some_and(|layout| !design.layouts.contains(&layout)) {
            self.stage.write().layout = None;
        }
    }

    /// Добавляет элемент: в точку панели, в группу или в середину панели.
    pub fn create(self, new: New, at: Option<Point>, home: Option<(String, usize)>) {
        let panel = self.stage.peek().panel;
        let mut id = String::new();
        self.change_design(|design| {
            id = editing::add(design, panel, new, at);
            let is_placed = catalog::kind(panel, &id).is_some_and(|kind| kind.is_placed());
            if let Some((group, index)) = home.filter(|_| is_placed) {
                editing::put(design, &id, &group, index);
            }
        });
        self.select(vec![id]);
    }

    pub fn remove_selected(self) {
        let ids = self.selection.peek().clone();
        if !ids.is_empty() {
            self.change_design(|design| editing::remove(design, &ids));
            self.select(Vec::new());
        }
    }

    /// Копирует выделенные свои элементы.
    pub fn duplicate_selected(self) {
        let ids = self.selection.peek().clone();
        let mut copies = Vec::new();
        self.change_design(|design| {
            copies.extend(ids.iter().filter_map(|id| editing::duplicate(design, id)));
        });
        if !copies.is_empty() {
            self.select(copies);
        }
    }

    /// Собирает выделенное в ряд или колонку. Без указания — так, как элементы
    /// уже стоят.
    pub fn group_selected(self, flow: Option<Flow>) {
        let (ids, areas) = (self.selection.peek().clone(), self.areas.peek().clone());
        let flow = flow.unwrap_or_else(|| {
            let around = areas.around(ids.iter().map(String::as_str));
            let is_wide =
                around.is_none_or(|area| area.right - area.left >= area.bottom - area.top);
            if is_wide { Flow::Row } else { Flow::Column }
        });
        let mut made = None;
        self.change_design(|design| made = editing::group(design, &ids, &areas, flow));
        if let Some(group) = made {
            self.select(vec![group]);
        }
    }

    pub fn ungroup_selected(self) {
        let ids = self.selection.peek().clone();
        let (areas, view) = (self.areas.peek().clone(), self.view.peek().clone());
        let groups = self.current().groups.into_iter();
        let groups: Vec<_> = groups.filter(|group| ids.contains(&group.id)).collect();
        if groups.is_empty() {
            return;
        }
        self.change_design(|design| {
            for group in &groups {
                editing::ungroup(design, &group.id, &areas, &view);
            }
        });
        self.select(groups.into_iter().flat_map(|group| group.items).collect());
    }

    pub fn select_all(self) {
        let view = self.view.peek().clone();
        let areas = self.areas.peek().clone();
        let is_shown = |id: &String| areas.get(id).is_some_and(|area| !covers(area, &view));
        let elements = self.current().elements.into_iter();
        self.select(
            elements
                .map(|element| element.id)
                .filter(is_shown)
                .collect(),
        );
    }

    /// Выделяет группу, в которой лежит выделенный элемент, а если её нет —
    /// снимает выделение.
    pub fn select_parent(self) {
        let design = self.current();
        let first = self.selection.peek().first().cloned();
        let parent = first.and_then(|id| ancestors(&design, &id).next().map(str::to_owned));
        self.select(parent.into_iter().collect());
    }

    /// Сдвигает выделенное стрелками.
    pub fn nudge(self, dx: f32, dy: f32) {
        let (ids, view) = (self.selection.peek().clone(), self.view.peek().clone());
        self.continue_design("nudge", |design| {
            editing::shift(design, &ids, &view, dx, dy);
        });
    }
}
