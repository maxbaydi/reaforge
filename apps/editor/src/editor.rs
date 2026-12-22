//! Общее состояние окна: проект, показ, выделение и действия над ними.

use std::collections::BTreeMap;
use std::rc::Rc;

use art::{ArtError, Slot};
use catalog::{Panel, Property};
use dioxus::prelude::*;
use editing::{Areas, New, View};
use library::Item;
use preview::{Gallery, Piece};
use project::{Area, Design, Flow, FontFile, Palette, Project, Props, Value, color_key};
use theme_io::Font;

use crate::document::Document;
use crate::drag::{Action, Drag, Point, ancestors, covers};
use crate::files::Question;
use crate::menu::Menu;
use crate::scene::{Built, Scene, own_slots, use_scene};
use crate::settings;
use crate::snapshot::Snapshot;
use crate::stage::{Page, Stage};
use crate::swap::Goal;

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
    pub boards: Memo<Built>,
    pub gallery: Memo<Result<Gallery, ArtError>>,
    /// Картинки открытой панели или окон.
    pub slots: Memo<Vec<Slot>>,
    pub view: Memo<View>,
    pub pieces: Memo<Vec<Piece>>,
    pub areas: Memo<Areas>,
    pub palette: Memo<Palette>,
    pub fonts: Memo<Vec<Font>>,
    /// Шрифты, установленные на компьютере. Пусто, пока список читается.
    pub faces: Signal<Vec<String>>,
    /// Шрифты, которые REAPER носит с собой: название → файл из его папки.
    pub bundled: Signal<BTreeMap<String, FontFile>>,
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
    /// Поле поиска элементов.
    pub finder: Signal<Option<Rc<MountedData>>>,
    pub menu: Signal<Option<Menu>>,
    /// Над окном держат файлы.
    pub files: Signal<bool>,
    /// Цель под иконкой или файлом, которые сейчас держат.
    pub over: Signal<Option<Goal>>,
    /// Показаны ли редкие настройки.
    pub advanced: Signal<bool>,
    /// Просьба показать выбранное, если оно за краем холста.
    pub reveal: Signal<bool>,
    /// Просьба открыть выбор иконки во вкладке «Вид».
    pub wants_signs: Signal<bool>,
    /// Снимок, с которого берут цвета.
    pub snapshot: Signal<Option<Snapshot>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

pub fn use_editor(open: impl FnOnce() -> Document) -> Editor {
    let document = use_signal(open);
    let stage = use_signal(|| {
        let mut stage = Stage::new(document.peek().project());
        stage.whole = !settings::load().single;
        stage
    });
    let drag: Signal<Option<Drag>> = use_signal(|| None);
    let Scene {
        boards,
        gallery,
        slots,
        view,
        pieces,
        areas,
    } = use_scene(document, stage, drag);
    let editor = Editor {
        document,
        stage,
        selection: use_signal(Vec::new),
        rule: use_signal(|| None),
        drag,
        pressed: use_signal(|| false),
        frame: use_signal(|| None),
        boards,
        gallery,
        slots,
        view,
        pieces,
        areas,
        palette: use_memo(move || document.read().project().palette.clone()),
        fonts: use_memo(move || document.read().project().fonts.clone()),
        faces: use_signal(Vec::new),
        bundled: use_signal(BTreeMap::new),
        notice: use_signal(|| None),
        question: use_signal(|| None),
        tab: use_signal(|| Tab::Look),
        picture: use_signal(|| None),
        library: use_signal(|| settings::library().items()),
        search: use_signal(|| Search {
            area: Area::Items,
            text: String::new(),
            key: None,
        }),
        finder: use_signal(|| None),
        menu: use_signal(|| None),
        files: use_signal(|| false),
        over: use_signal(|| None),
        advanced: use_signal(|| settings::load().advanced),
        reveal: use_signal(|| false),
        wants_signs: use_signal(|| false),
        snapshot: use_signal(|| None),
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
        let stage = self.stage.peek().restart(self.document.peek().project());
        self.stage.set(stage);
        self.select(Vec::new());
    }

    pub fn rename(mut self, name: String) {
        self.document
            .write()
            .edit("name", |project| project.name = name);
    }

    /// Показывает всё окно REAPER сразу.
    pub fn show_whole(self) {
        self.turn(true);
    }

    /// Меняет холст и запоминает выбор.
    fn turn(mut self, whole: bool) {
        if self.stage.peek().whole != whole {
            self.stage.write().whole = whole;
            settings::change(|settings| settings.single = !whole);
        }
    }

    /// Показывает одну панель крупно.
    pub fn show(mut self, panel: Panel) {
        self.turn(false);
        self.focus(panel, 0);
        self.stage.write().fit();
        self.select(Vec::new());
    }

    /// Показывает открытую панель отдельно, не теряя выбранного: там её можно
    /// сделать шире и увидеть то, что на общем холсте не помещается.
    pub fn show_alone(mut self) {
        self.turn(false);
        self.stage.write().fit();
        // Широкая панель может не войти в окно и одна: выбранное — на виду.
        self.reveal.set(true);
    }

    /// Показывает одну страницу, на которой нет панели.
    pub fn show_page(self, page: Page) {
        self.turn(false);
        self.focus_page(page);
        self.select(Vec::new());
    }

    /// Открывает панель для правки, не меняя холст.
    pub fn focus(mut self, panel: Panel, example: usize) {
        let (page, known, is_open) = {
            let stage = self.stage.peek();
            (stage.page, stage.panel, stage.is_open(panel, example))
        };
        if is_open {
            return;
        }
        self.stage.write().open(panel, example);
        // На другом треке выбран тот же элемент, на другой панели — ничего.
        if (page, known) != (Page::Panel, panel) {
            self.select(Vec::new());
        }
        if page == Page::Colors && *self.tab.peek() == Tab::Properties {
            self.tab.set(Tab::Look);
        }
    }

    /// Открывает для правки кнопки или цвета окон.
    pub fn focus_page(mut self, page: Page) {
        if self.stage.peek().page != page {
            self.stage.write().page = page;
            self.select(Vec::new());
        }
        self.tab.set(match page {
            Page::Colors => Tab::Properties,
            Page::Panel | Page::Buttons => Tab::Look,
        });
    }

    /// Выбирает кнопку вне панелей.
    pub fn focus_button(mut self, image: &str) {
        self.focus_page(Page::Buttons);
        self.picture.set(Some(image.to_owned()));
    }

    /// Выбирает цвет окон.
    pub fn focus_color(mut self, key: &'static str) {
        self.focus_page(Page::Colors);
        let mut search = self.search.write();
        search.text.clear();
        search.key = Some(key);
        if let Some(known) = color_key(key) {
            search.area = known.area;
        }
    }

    /// Окно программы изменило ширину холста.
    pub fn measure(mut self, room: f32) {
        let room = room.floor();
        if self.stage.peek().room != room {
            self.stage.write().room = room;
        }
    }

    /// Картинки другой панели холста.
    pub fn slots_of(&self, panel: Panel) -> Vec<Slot> {
        match self.gallery.read().as_ref() {
            Ok(gallery) => own_slots(gallery, self.document.read().project(), Some(panel)),
            Err(_) => Vec::new(),
        }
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
                editing::put(design, std::slice::from_ref(&id), &group, index);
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

    /// Скрывает или показывает элементы при том виде панели, который открыт.
    pub fn set_visible(self, ids: &[String], shown: bool) {
        let view = self.view.peek().clone();
        self.change_design(|design| {
            for id in ids {
                let props = Props::from([(Property::Visible, Value::Flag(shown))]);
                editing::write_visible(design, id, &view, props);
            }
        });
    }

    /// Несут ли сейчас мышью иконку.
    pub fn has_icon(&self) -> bool {
        let drag = self.drag.read();
        let is_icon = |drag: &Drag| drag.moved && matches!(drag.action, Action::Icon(_));
        drag.as_ref().is_some_and(is_icon)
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
