//! Что сейчас выбрано и какими картинками это нарисовано.

use art::Slot;
use catalog::Format;
use dioxus::prelude::*;
use project::suits;

use crate::editor::Editor;
use crate::stage::Page;
use crate::swap::Goal;
use crate::text::t;
use crate::{names, signs};

pub struct Subject {
    /// `None` — фон панели или несколько элементов сразу.
    pub goal: Option<Goal>,
    pub title: String,
    /// Все состояния выбранного.
    pub slots: Vec<Slot>,
    /// Те из них, которых касается правка: во вкладке «Вид» можно выбрать одно.
    pub chosen: Vec<Slot>,
    /// Картинки, у которых вид общий с выбранными: у кнопки окна это все её
    /// состояния.
    family: Vec<Slot>,
}

impl Subject {
    pub fn new(editor: &Editor) -> Self {
        let (page, panel) = {
            let stage = editor.stage.read();
            (stage.page, stage.panel)
        };
        let picture = editor.picture.read();
        let selection = editor.selection.read();
        let all = editor.slots.read();
        let is_own = |slot: &&Slot| match page {
            Page::Buttons | Page::Colors => picture.as_ref() == Some(&slot.image),
            // Без выделения показан фон самой панели.
            Page::Panel if selection.is_empty() => slot.element.is_empty(),
            Page::Panel => selection.contains(&slot.element),
        };
        let slots: Vec<Slot> = all.iter().filter(is_own).cloned().collect();
        let is_chosen = |slot: &&Slot| picture.as_ref().is_none_or(|name| slot.image == *name);
        let mut chosen: Vec<Slot> = slots.iter().filter(is_chosen).cloned().collect();
        if chosen.is_empty() {
            chosen.clone_from(&slots);
        }
        let goal = match (page, picture.as_ref(), selection.as_slice()) {
            (Page::Buttons, Some(name), _) => Some(Goal::Button(name.clone())),
            (Page::Panel, _, [id]) => Some(Goal::Element(panel, id.clone())),
            _ => None,
        };
        let family = match &goal {
            Some(Goal::Button(name)) => {
                let kin = art::kin(&all, name);
                let slots = all.iter().filter(|slot| kin.contains(&slot.image));
                slots.cloned().collect()
            }
            _ => chosen.clone(),
        };
        let title = match (&goal, selection.len()) {
            (Some(Goal::Button(name)), _) => signs::window_image(name),
            (Some(Goal::Element(_, id)), _) => names::item(&editor.design(), panel, id),
            (None, 0) => t("Фон панели", "Panel background").to_owned(),
            (None, many) => format!("{}: {many}", t("Выделено", "Selected")),
        };
        Self {
            goal,
            title,
            slots,
            chosen,
            family,
        }
    }

    /// Картинки, которым достанется новая иконка: у одной кнопки — все состояния с
    /// тем же знаком, у нескольких — все сразу.
    pub fn icons(&self, editor: &Editor) -> Vec<String> {
        let buttons = self.chosen.iter();
        let mut buttons = buttons
            .filter(|slot| slot.format == Format::Button)
            .peekable();
        match &self.goal {
            Some(goal) if buttons.peek().is_some() => editor.sign_images(goal),
            _ => buttons.map(|slot| slot.image.clone()).collect(),
        }
    }

    /// Картинки по родам видов: у фейдера это жёлоб и движок, а ручка — отдельно.
    pub fn kinds(&self, editor: &Editor) -> Vec<(Format, Vec<String>)> {
        let document = editor.document.read();
        let skins = &document.project().art.skins;
        let mut kinds: Vec<(Format, Vec<String>)> = Vec::new();
        for slot in &self.family {
            let known = kinds.iter_mut().find(|(format, _)| {
                let mut skins = skins.iter();
                let is_common = skins
                    .any(|skin| suits(&skin.shape, *format) && suits(&skin.shape, slot.format));
                *format == slot.format || is_common
            });
            match known {
                Some((_, images)) => images.push(slot.image.clone()),
                None => kinds.push((slot.format, vec![slot.image.clone()])),
            }
        }
        kinds
    }
}
