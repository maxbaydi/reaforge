//! Меню по правой кнопке: быстрая правка, замена иконки или рисунка и действия над
//! элементом.

use art::Slot;
use catalog::window_image;
use dioxus::prelude::*;
use project::{Flow, Picture};

use crate::canvas::point;
use crate::colors::reset_key;
use crate::crop::{self, Part};
use crate::drag::Point;
use crate::editor::{Editor, Tab, editor};
use crate::files;
use crate::quick::{Quick, clip_image};
use crate::reaper::{self, ViewItems};
use crate::signs;
use crate::stage::Page;
use crate::subject::Subject;
use crate::swap::Goal;
use crate::text::t;

/// Открытое меню: где оно и на чём нажали. Без цели — на фоне панели или на
/// цвете окна.
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    at: Point,
    goal: Option<Goal>,
}

/// Ставит меню рядом с тем, на чём нажали, чтобы правка была видна сразу. Если
/// места рядом нет, меню остаётся у указателя.
const ASIDE: &str = r#"
const [x, y] = await dioxus.recv();
const menu = document.querySelector(".menu");
const GAP = 8;
// Насколько меню правее указателя, если рядом с предметом места нет.
const BESIDE = 6;
// Дальше от указателя меню пришлось бы искать.
const FAR = 240;
// Сверху и снизу раскрытые цвета могут закрыть предмет: сбоку лучше.
const RELUCTANCE = 60;
const known = ".stage :is([data-selected], .board[data-open=true], .window-button[aria-pressed=true], .spot[data-chosen=true])";
const areas = [...document.querySelectorAll(known)].map((node) => node.getBoundingClientRect());
const held = areas.filter((area) => x >= area.left && x <= area.right && y >= area.top && y <= area.bottom);
const [area] = held.sort((a, b) => a.width * a.height - b.width * b.height);
if (menu) {
  const width = menu.offsetWidth;
  // У края окна меню сжато, а нужна высота всего, что в нём есть.
  const height = Math.min(menu.scrollHeight + menu.offsetHeight - menu.clientHeight, innerHeight - 2 * GAP);
  const within = (at, length, whole) => Math.max(GAP, Math.min(at, whole - length - GAP));
  const [left, top] = [within(x - 20, width, innerWidth), within(y - 20, height, innerHeight)];
  const places = !area ? [] : [
    { left: area.right + GAP, top, extra: 0 },
    { left: area.left - width - GAP, top, extra: 0 },
    { left, top: area.bottom + GAP, extra: RELUCTANCE },
    { left, top: area.top - height - GAP, extra: RELUCTANCE },
  ];
  const away = (at, start, length) => Math.max(start - at, at - start - length, 0);
  const distance = (place) =>
    Math.hypot(away(x, place.left, width), away(y, place.top, height)) + place.extra;
  const fits = (place) =>
    place.left >= GAP && place.top >= GAP &&
    place.left + width <= innerWidth - GAP && place.top + height <= innerHeight - GAP;
  const beside = { left: within(x + BESIDE, width, innerWidth), top: within(y, height, innerHeight) };
  const [best = beside] = places.filter((place) => fits(place) && distance(place) <= FAR)
    .sort((a, b) => distance(a) - distance(b));
  menu.style.setProperty("--left", `${best.left}px`);
  menu.style.setProperty("--top", `${best.top}px`);
}
"#;

impl Editor {
    /// Правая кнопка на том, что уже открыто для правки.
    pub fn open_menu(mut self, event: &MouseEvent, goal: Option<Goal>) {
        event.prevent_default();
        event.stop_propagation();
        let at = point(&*event.data());
        self.menu.set(Some(Menu { at, goal }));
    }

    /// Правая кнопка на панели: что под ней, становится известно не сразу.
    pub fn open_menu_at(mut self, event: &MouseEvent) {
        event.prevent_default();
        let at = point(&*event.data());
        let panel = self.stage.peek().panel;
        spawn(async move {
            let id = self.element_at(at).await;
            match &id {
                Some(id) if self.selection.peek().contains(id) => {}
                Some(id) => self.select(vec![id.clone()]),
                None => self.select(Vec::new()),
            }
            let goal = id.map(|id| Goal::Element(panel, id));
            self.menu.set(Some(Menu { at, goal }));
        });
    }

    fn pictures(&self, images: &[String]) -> Vec<Picture> {
        let document = self.document.peek();
        let known = &document.project().art.images;
        let own = images.iter().filter_map(|image| known.get(image));
        own.cloned().collect()
    }

    /// Есть ли у картинок свой знак или рисунок. Картинку, без которой REAPER
    /// обходится, тема поменяла уже тем, что задала.
    fn is_changed(&self, images: &[String]) -> bool {
        let pictures = self.pictures(images);
        let is_extra = |image: &String| window_image(image).is_some_and(|known| known.is_extra);
        let is_drawn = |picture: &Picture| picture.glyph.is_some() || picture.file.is_some();
        pictures.iter().any(is_drawn) || !pictures.is_empty() && images.iter().all(is_extra)
    }

    /// Возвращает картинкам обычный знак и вид.
    pub fn restore(self, images: &[String]) {
        self.change(|project| editing::restore_pictures(project, images));
    }
}

#[component]
pub fn ContextMenu() -> Element {
    let editor = editor();
    let Some(Menu { at, goal }) = editor.menu.read().clone() else {
        return rsx! {};
    };
    let mut menu = editor.menu;
    let shown = goal.as_ref().and_then(|goal| editor.shown_button(goal));
    let page = editor.stage.read().page;
    let has_selection = page == Page::Panel && goal.is_some();
    rsx! {
        div {
            class: "menu-shade",
            onpointerdown: move |event| {
                event.stop_propagation();
                menu.set(None);
            },
            oncontextmenu: move |event| {
                event.prevent_default();
                event.stop_propagation();
                menu.set(None);
            },
            div {
                class: "menu",
                role: "menu",
                style: "--left:{at.0}px;--top:{at.1}px",
                onmounted: move |_| {
                    // Без ответа страницы меню остаётся у указателя.
                    let _ = document::eval(ASIDE).send([at.0, at.1]);
                },
                onpointerdown: move |event| event.stop_propagation(),
                Quick {}
                hr {}
                match (page, shown, goal) {
                    (Page::Colors, ..) => rsx! {
                        ColorItems {}
                        ViewItems { views: editor.search.read().key.map_or(&[][..], reaper::of_key) }
                    },
                    (_, Some(shown), Some(goal)) => rsx! {
                        ButtonItems { goal, shown }
                    },
                    (_, _, goal) => rsx! {
                        PictureItems { goal }
                    },
                }
                if has_selection {
                    ElementItems {}
                    ViewItems { views: reaper::of_panel(editor.stage.read().panel) }
                }
            }
        }
    }
}

/// Строка меню: сначала закрывает его, потом работает.
#[component]
fn Choice(
    name: String,
    #[props(default)] keys: &'static str,
    /// Первой строке достаётся фокус: меню можно пройти с клавиатуры.
    #[props(default)]
    first: bool,
    onclick: EventHandler<()>,
) -> Element {
    let mut menu = editor().menu;
    rsx! {
        button {
            role: "menuitem",
            onmounted: move |event| async move {
                if first {
                    files::focus(event).await;
                }
            },
            onclick: move |_| {
                menu.set(None);
                onclick.call(());
            },
            span { "{name}" }
            if !keys.is_empty() {
                kbd { {keys} }
            }
        }
    }
}

/// Замена иконки кнопки.
#[component]
fn ButtonItems(goal: Goal, shown: String) -> Element {
    let mut editor = editor();
    let images = editor.sign_images(&goal);
    let has_own = editor.is_changed(&images);
    let own = images.clone();
    // Из чужой темы берут кнопку во всех её состояниях сразу.
    let states = images.clone();
    // С эталона — по одному состоянию; первым ждёт то, что сейчас на виду.
    let parts = match &goal {
        Goal::Element(_, id) => {
            let slots = editor.slots.read();
            crop::parts(slots.iter().filter(|slot| slot.element == *id))
        }
        Goal::Button(_) => vec![Part {
            name: String::new(),
            images: vec![shown.clone()],
        }],
    };
    let at_shown = parts.iter().position(|part| part.images.contains(&shown));
    let title = Subject::new(&editor).title;
    let can_crop = editor.can_crop() && !parts.is_empty();
    let whole = shown.clone();
    rsx! {
        Choice {
            name: t("Заменить иконку…", "Replace the icon…"),
            first: true,
            onclick: move |()| editor.ask_sign(images.clone()),
        }
        Choice {
            name: t("Выбрать иконку из каталога", "Choose an icon from the catalogue"),
            onclick: move |()| {
                editor.tab.set(Tab::Look);
                editor.wants_signs.set(true);
            },
        }
        Choice {
            name: t("Заменить кнопку рисунком…", "Replace the whole button…"),
            onclick: move |()| editor.ask_drawing(vec![whole.clone()]),
        }
        Choice {
            name: t("Взять из темы REAPER…", "Take from a REAPER theme…"),
            onclick: move |()| editor.ask_donor(states.clone()),
        }
        if can_crop {
            Choice {
                name: t("Взять с эталона…", "Take from the reference…"),
                onclick: move |()| {
                    editor.ask_crop(title.clone(), parts.clone(), at_shown.unwrap_or_default())
                },
            }
        }
        if has_own {
            Choice {
                name: t("Вернуть обычную иконку", "Restore the usual icon"),
                onclick: move |()| editor.restore(&own),
            }
        }
    }
}

/// Замена рисунков элемента, который не кнопка, фона панели или картинки окна.
#[component]
fn PictureItems(goal: Option<Goal>) -> Element {
    let editor = editor();
    let slots = editor.slots.read();
    let is_own = |slot: &&Slot| match &goal {
        Some(Goal::Element(_, id)) => slot.element == *id,
        Some(Goal::Button(image)) => slot.image == *image,
        None => slot.element.is_empty(),
    };
    let own: Vec<Slot> = slots.iter().filter(is_own).cloned().collect();
    let mut states: Vec<(&'static str, Vec<String>)> = Vec::new();
    for slot in &own {
        let name = signs::state(slot.state);
        match states.iter_mut().find(|(known, _)| *known == name) {
            Some((_, images)) => images.push(slot.image.clone()),
            None => states.push((name, vec![slot.image.clone()])),
        }
    }
    let parts = crop::parts(own.iter());
    let place = match &goal {
        Some(Goal::Button(image)) => Some(image.clone()),
        _ => None,
    };
    let subject = match &place {
        Some(image) => signs::window_image(image),
        None => Subject::new(&editor).title,
    };
    // Место окна, у которого был только цвет, открывается картинкой: дальше правят
    // уже её.
    let open = move || {
        if let Some(image) = &place {
            editor.focus_button(image);
        }
    };
    let can_crop = editor.can_crop() && !parts.is_empty();
    // Из чужой темы берут всё сразу: жёлоб с движком, фон во всех состояниях.
    let ready = own.iter().filter(|slot| art::takes_ready(slot.format));
    let ready: Vec<String> = ready.map(|slot| slot.image.clone()).collect();
    let all: Vec<String> = own.into_iter().map(|slot| slot.image).collect();
    let has_own = editor.is_changed(&all);
    let is_single = states.len() == 1;
    // У фона рисунок меняют редко, а состояний много: они ждут своего щелчка.
    let mut unfolded = use_signal(|| false);
    let is_folded = goal.is_none() && !is_single && !unfolded();
    let replace = t("Заменить рисунок", "Replace the picture");
    let title = |state: &str| match is_single {
        true => format!("{replace}…"),
        false => format!("{replace}: {}…", state.to_lowercase()),
    };
    rsx! {
        if is_folded {
            button { role: "menuitem", onclick: move |_| unfolded.set(true),
                span { "{replace}…" }
            }
        } else {
            for (at , (state , images)) in states.into_iter().enumerate() {
                Choice {
                    key: "{state}",
                    name: title(state),
                    first: at == 0,
                    onclick: {
                        let open = open.clone();
                        move |()| {
                            open();
                            editor.ask_drawing(images.clone());
                        }
                    },
                }
            }
        }
        if !ready.is_empty() {
            Choice {
                name: t("Взять из темы REAPER…", "Take from a REAPER theme…"),
                onclick: {
                    let open = open.clone();
                    move |()| {
                        open();
                        editor.ask_donor(ready.clone());
                    }
                },
            }
        }
        if can_crop {
            Choice {
                name: t("Взять с эталона…", "Take from the reference…"),
                onclick: move |()| {
                    open();
                    editor.ask_crop(subject.clone(), parts.clone(), 0);
                },
            }
        }
        if has_own {
            Choice {
                name: t("Вернуть обычный рисунок", "Restore the usual picture"),
                onclick: move |()| editor.restore(&all),
            }
        }
    }
}

/// Цвет окна или клип: свой рисунок и возврат к палитре.
#[component]
fn ColorItems() -> Element {
    let editor = editor();
    let search = editor.search.read();
    let (Some(key), picture) = (search.key, search.picture) else {
        return rsx! {};
    };
    let is_own = editor.document.read().project().colors.contains_key(key);
    let images: Vec<String> = clip_image(Some(key))
        .map(str::to_owned)
        .into_iter()
        .collect();
    let has_own = editor.is_changed(&images);
    let drawn = images.clone();
    rsx! {
        if let Some(image) = picture {
            PictureItems { goal: Goal::Button(image.to_owned()) }
        }
        if !images.is_empty() {
            Choice {
                name: t("Заменить рисунком…", "Replace with a picture…"),
                first: true,
                onclick: move |()| editor.ask_drawing(images.clone()),
            }
        }
        if has_own {
            Choice {
                name: t("Вернуть обычный рисунок", "Restore the usual picture"),
                onclick: move |()| editor.restore(&drawn),
            }
        }
        if is_own {
            Choice {
                name: t("Вернуть цвет палитры", "Back to the palette color"),
                onclick: move |()| reset_key(key),
            }
        }
    }
}

/// Действия над выделенным.
#[component]
fn ElementItems() -> Element {
    let editor = editor();
    let ids = editor.selection.read().clone();
    let design = editor.design();
    let is_group = design.groups.iter().any(|group| ids.contains(&group.id));
    let is_own = ids.iter().any(|id| id.starts_with(catalog::CUSTOM_PREFIX));
    let is_pair = ids.len() > 1;
    rsx! {
        hr {}
        if is_pair {
            Choice {
                name: t("Собрать в ряд", "Group into a row"),
                onclick: move |()| editor.group_selected(Some(Flow::Row)),
            }
            Choice {
                name: t("Собрать в колонку", "Group into a column"),
                onclick: move |()| editor.group_selected(Some(Flow::Column)),
            }
        }
        if is_group {
            Choice {
                name: t("Разобрать группу", "Ungroup"),
                keys: "Ctrl+Shift+G",
                onclick: move |()| editor.ungroup_selected(),
            }
        }
        if is_own {
            Choice {
                name: t("Сделать копию", "Duplicate"),
                keys: "Ctrl+D",
                onclick: move |()| editor.duplicate_selected(),
            }
        }
        Choice {
            name: t("Скрыть", "Hide"),
            onclick: move |()| editor.set_visible(&ids, false),
        }
        Choice {
            name: t("Удалить с панели", "Remove from the panel"),
            keys: "Delete",
            onclick: move |()| editor.remove_selected(),
        }
    }
}
