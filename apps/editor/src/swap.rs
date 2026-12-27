//! Замена иконок и рисунков: из файла, из каталога, целым набором.

use std::path::{Path, PathBuf};

use art::Slot;
use catalog::{Format, Panel};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use library::{Found, Sorted, sort_out};
use preview::Piece;
use project::{Art, File, Glyph, Icon, Scale};

use crate::drag::fills;
use crate::editor::{Editor, Notice, editor};
use crate::files;
use crate::messages;
use crate::scene::unscaled;
use crate::snapshot::is_snapshot;
use crate::stage::Page;
use crate::stand::place;
use crate::text::t;

/// Куда можно положить новую иконку или рисунок.
#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    Element(Panel, String),
    /// Кнопка или фон вне панелей: имя картинки.
    Button(String),
}

/// Новая иконка.
#[derive(Clone, Debug, PartialEq)]
pub enum Sign {
    Builtin(Icon),
    /// Из каталога.
    Found(Found),
    /// Из файла: его имя и содержимое.
    Own(String, File),
}

impl Sign {
    fn put(&self, art: &mut Art) -> Glyph {
        match self {
            Self::Builtin(icon) => Glyph::Icon(*icon),
            Self::Found(found) => Glyph::File(found.put(art)),
            Self::Own(name, file) => Glyph::File(art.add_file(name, file.clone())),
        }
    }
}

impl Editor {
    /// Картинка кнопки, которую сейчас видно. Состояние, выбранное во вкладке
    /// «Вид», важнее показанного. `None` — это не кнопка.
    pub fn shown_button(&self, goal: &Goal) -> Option<String> {
        let slots = self.slots.read();
        let id = match goal {
            Goal::Button(image) => {
                let mut slots = slots.iter();
                let is_button = |slot: &Slot| slot.image == *image && slot.format == Format::Button;
                return slots.any(is_button).then(|| image.clone());
            }
            Goal::Element(_, id) => id,
        };
        let own = slots.iter();
        let own = own.filter(|slot| slot.element == *id && slot.format == Format::Button);
        let own: Vec<String> = own.map(|slot| slot.image.clone()).collect();
        let chosen = self.picture.read().clone();
        let pieces = self.pieces.read();
        let piece = pieces.iter().find(|piece| piece.id == *id);
        let shown = piece.and_then(|piece| piece.image.clone());
        let is_own = |image: &String| own.contains(image);
        let image = chosen.filter(is_own).or(shown.filter(is_own));
        image.or_else(|| own.first().cloned())
    }

    /// Картинки, которым достанется новая иконка: все состояния кнопки с тем же
    /// знаком или одно, если оно выбрано во вкладке «Вид».
    pub fn sign_images(&self, goal: &Goal) -> Vec<String> {
        let Some(shown) = self.shown_button(goal) else {
            return Vec::new();
        };
        let is_chosen = self.picture.read().as_ref() == Some(&shown);
        match goal {
            Goal::Element(..) if is_chosen => vec![shown],
            _ => art::kin(&self.slots.read(), &shown),
        }
    }

    pub fn change_sign(self, images: &[String], sign: &Sign) {
        self.change(|project| {
            let glyph = sign.put(&mut project.art);
            editing::change_pictures(project, images, |picture| {
                picture.glyph = Some(glyph.clone());
                // Под готовым рисунком кнопки новой иконки не было бы видно.
                picture.file = None;
            });
        });
    }

    pub fn change_drawing(self, images: &[String], name: &str, file: File) {
        self.change(|project| {
            let name = project.art.add_file(name, file);
            editing::change_pictures(project, images, |picture| picture.draw(name.clone()));
        });
    }

    /// Открывает то, на что отпустили иконку или файл.
    fn aim(self, goal: &Goal) {
        match goal {
            Goal::Element(panel, id) => {
                let example = self.stage.peek().example;
                self.focus(*panel, example);
                self.select(vec![id.clone()]);
            }
            Goal::Button(image) => self.focus_button(image),
        }
    }

    /// Кладёт иконку туда, где её отпустили.
    pub fn drop_sign(self, goal: &Goal, sign: &Sign) {
        self.aim(goal);
        let images = self.sign_images(goal);
        if !images.is_empty() {
            self.change_sign(&images, sign);
        }
    }

    /// Спрашивает файл и ставит его иконкой. Вопрос задаёт меню, которое тут же
    /// закрывается: обычная задача закрылась бы вместе с ним.
    pub fn ask_sign(self, images: Vec<String>) {
        spawn_forever(async move {
            if let Some((name, file)) = files::pick_picture(self, true).await {
                self.change_sign(&images, &Sign::Own(name, file));
            }
        });
    }

    /// Спрашивает файл и рисует им картинки целиком.
    pub fn ask_drawing(self, images: Vec<String>) {
        spawn_forever(async move {
            if let Some((name, file)) = files::pick_picture(self, false).await {
                self.change_drawing(&images, &name, file);
            }
        });
    }

    /// Файлы, брошенные в окно: один на кнопке меняет её, остальные
    /// распределяются по именам.
    pub fn accept(mut self, dropped: Vec<PathBuf>, goal: Option<Goal>) {
        if let ([path], None) = (dropped.as_slice(), &goal)
            && is_snapshot(path)
        {
            return self.read_snapshot(path);
        }
        let mut paths = Vec::new();
        for path in &dropped {
            collect(path, &mut paths);
        }
        let result = match (paths.as_slice(), goal) {
            ([], _) => Err(t(
                "Здесь нет файлов SVG или PNG",
                "There are no SVG or PNG files here",
            )
            .to_owned()),
            ([path], Some(goal)) => self.replace_one(path, &goal),
            _ => self.replace_set(paths),
        };
        if let Err(message) = result {
            self.notice.set(Some(Notice::Failure(message)));
        }
    }

    fn replace_one(self, path: &Path, goal: &Goal) -> Result<(), String> {
        self.aim(goal);
        let images = self.sign_images(goal);
        if !images.is_empty() {
            let (name, file) = files::read_picture(path, true)?;
            self.change_sign(&images, &Sign::Own(name, file));
            return Ok(());
        }
        let image = match goal {
            Goal::Element(_, id) => {
                main_slot(&self.slots.read(), id).map(|slot| slot.image.clone())
            }
            Goal::Button(image) => Some(image.clone()),
        };
        if let Some(image) = image {
            let (name, file) = files::read_picture(path, false)?;
            self.change_drawing(&[image], &name, file);
        }
        Ok(())
    }

    fn replace_set(mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        let stem = |path: &PathBuf| {
            let stem = path.file_stem().unwrap_or_default();
            stem.to_string_lossy().into_owned()
        };
        let named = paths.into_iter().map(|path| (stem(&path), path)).collect();
        let Sorted { chosen, unused } = sort_out(named);
        let mut signs = Vec::new();
        let mut failures = Vec::new();
        for (path, purpose) in chosen {
            match files::read_picture(&path, true) {
                Ok((_, file)) => signs.push((purpose, file)),
                Err(message) => failures.push(message),
            }
        }
        let unused: Vec<String> = unused.iter().map(|path| files::file_name(path)).collect();
        let message = messages::icons_replaced(signs.len(), &unused, &failures);
        if signs.is_empty() {
            return Err(message);
        }
        self.change(|project| {
            for (purpose, file) in signs {
                purpose.put(file, &mut project.art);
            }
        });
        self.notice.set(Some(Notice::Info(message)));
        Ok(())
    }
}

/// Рисунки по этому пути: сам файл или всё, что лежит в папке.
fn collect(path: &Path, into: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let entries = std::fs::read_dir(path).into_iter().flatten().flatten();
        let mut inside: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
        inside.sort();
        for path in inside {
            collect(&path, into);
        }
        return;
    }
    if files::PICTURES.contains(&&*files::extension(path)) {
        into.push(path.to_path_buf());
    }
}

/// Главная картинка элемента, который не кнопка: у фейдера это движок.
fn main_slot<'a>(slots: &'a [Slot], id: &str) -> Option<&'a Slot> {
    let own = || slots.iter().filter(|slot| slot.element == id);
    let thumb = own().find(|slot| matches!(slot.format, Format::Thumb(_)));
    thumb.or_else(|| own().next())
}

/// Отмечает цель под указателем и снимает отметку, когда он ушёл.
pub fn enter(goal: Goal) {
    editor().over.set(Some(goal));
}

pub fn leave(goal: &Goal) {
    let mut over = editor().over;
    if over.peek().as_ref() == Some(goal) {
        over.set(None);
    }
}

/// Места на панели, куда можно отпустить иконку или файл.
#[component]
pub fn Goals(
    panel: Panel,
    pieces: Vec<Piece>,
    /// Размер панели в пикселях темы.
    size: (f32, f32),
    scale: Scale,
) -> Element {
    let editor = editor();
    let has_icon = use_memo(move || editor.has_icon());
    let has_files = *editor.files.read();
    if !has_icon() && !has_files {
        return rsx! {};
    }
    let slots = editor.slots_of(panel);
    let fits = |id: &str| {
        let mut own = slots.iter().filter(|slot| slot.element == id);
        // Иконка нужна только кнопкам, файл — всему, что рисуется.
        own.any(|slot| has_files || slot.format == Format::Button)
    };
    let zoom = f32::from(editor.stage.read().zoom());
    let over = editor.over.read();
    let is_seen = |piece: &&Piece| !fills(unscaled(piece.area, scale.factor()), size);
    let pieces = pieces.iter().filter(|piece| fits(&piece.id));
    rsx! {
        for piece in pieces.filter(is_seen) {
            GoalMark {
                key: "{piece.id}",
                goal: Goal::Element(panel, piece.id.clone()),
                style: place(piece.area, zoom),
                is_over: *over == Some(Goal::Element(panel, piece.id.clone())),
            }
        }
    }
}

#[component]
fn GoalMark(goal: Goal, style: String, is_over: bool) -> Element {
    let id = match &goal {
        Goal::Element(_, id) | Goal::Button(id) => id.clone(),
    };
    let (entered, dragged) = (goal.clone(), goal.clone());
    let (left, taken) = (goal.clone(), goal);
    rsx! {
        div {
            class: "goal",
            "data-goal": "{id}",
            "data-over": "{is_over}",
            style,
            onpointerenter: move |_| enter(entered.clone()),
            onpointerleave: move |_| leave(&left),
            ondragover: move |_| enter(dragged.clone()),
            ondragleave: move |_| leave(&taken),
        }
    }
}

/// Подсказка, пока над окном держат файлы.
#[component]
pub fn Invitation() -> Element {
    let editor = editor();
    if !(editor.files)() {
        return rsx! {};
    }
    let stage = editor.stage.read();
    let hint = match stage.page {
        Page::Colors if !stage.whole => t(
            "Отпустите набор иконок: файлы найдут свои кнопки по именам",
            "Drop an icon set: the files find their buttons by name",
        ),
        _ => t(
            "Один файл отпустите на кнопке. Набор или папка найдут свои кнопки по именам",
            "Drop one file on a button. A set or a folder finds its buttons by name",
        ),
    };
    rsx! {
        div { class: "invitation", role: "status", {hint} }
    }
}
