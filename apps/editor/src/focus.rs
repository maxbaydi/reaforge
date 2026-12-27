//! Что открыто для правки: панель, картинка окна или цвет.

use catalog::Panel;
use dioxus::prelude::*;
use project::color_key;

use crate::editor::{Editor, Tab};
use crate::stage::Page;

impl Editor {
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
        search.picture = None;
        if let Some(known) = color_key(key) {
            search.area = known.area;
        }
    }

    /// Выбирает место окна: его рисунок, а пока его нет — цвет.
    pub fn focus_place(mut self, key: &'static str, picture: Option<&'static str>) {
        match picture.filter(|image| self.is_own(image)) {
            Some(image) => self.focus_button(image),
            None => {
                self.focus_color(key);
                self.search.write().picture = picture;
            }
        }
    }

    /// Задаёт ли тема эту картинку вне панелей.
    pub fn is_own(&self, image: &str) -> bool {
        let gallery = self.gallery.read();
        gallery.as_ref().is_ok_and(|gallery| gallery.is_own(image))
    }
}
