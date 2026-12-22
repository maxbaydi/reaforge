//! Поиск элемента по всей теме: панели, группы и кнопки окон.
//!
//! Понимает названия на обоих языках, имена из файлов REAPER и обычные слова:
//! «mute» находит «Мьют», «дискета» — кнопку сохранения.

use catalog::{Panel, Window, window_images};
use dioxus::prelude::*;
use project::{Design, Icon, Project, color_keys};

use crate::editor::{Editor, Tab, editor};
use crate::input::Input;
use crate::stage::Page;
use crate::text::{LANGUAGE, Language, t};
use crate::{icon, names, signs};

/// Что найдено.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// Элемент или группа панели.
    Item(Panel, String),
    /// Кнопка вне панелей: имя её картинки.
    Button(&'static str),
    /// Цвет окон: его ключ.
    Color(&'static str),
}

/// Насколько слово близко к самому элементу. Меньше — ближе.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kin {
    Name,
    /// Имя картинки или обычное название знака.
    Alias,
    /// Панель или окно, где он стоит.
    Home,
}

/// Как совпало слово. Меньше — точнее.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Match {
    Whole,
    Start,
    WordStart,
    Inside,
    /// Слово в названии стоит в другом падеже: «скорости» при поиске «скорость».
    Stem,
}

/// Совпадение внутри слова ищется с такой длины: иначе подошло бы всё подряд.
const LONG: usize = 3;
/// Самая короткая основа слова и самое длинное окончание.
const STEM: usize = 5;
const ENDING: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub place: Place,
    names: [String; 2],
    homes: [&'static str; 2],
    texts: Vec<(Kin, String)>,
}

impl Entry {
    fn new(
        place: Place,
        name: impl Fn(Language) -> String,
        home: impl Fn(Language) -> &'static str,
        aliases: impl IntoIterator<Item = String>,
    ) -> Self {
        let (names, homes) = (Language::ALL.map(name), Language::ALL.map(home));
        let own = names.iter().map(|name| (Kin::Name, plain(name)));
        let id = match &place {
            Place::Item(_, id) => Some((Kin::Name, plain(id))),
            Place::Button(_) | Place::Color(_) => None,
        };
        let aliases = aliases.into_iter().map(|name| (Kin::Alias, plain(&name)));
        let around = homes.iter().map(|home| (Kin::Home, plain(home)));
        let texts = own.chain(id).chain(aliases).chain(around).collect();
        Self {
            place,
            names,
            homes,
            texts,
        }
    }

    pub fn name(&self, language: Language) -> &str {
        let [russian, english] = &self.names;
        language.choose(russian, english)
    }

    pub fn home(&self, language: Language) -> &'static str {
        let [russian, english] = self.homes;
        language.choose(russian, english)
    }

    /// Насколько элемент подходит под слово. `None` — не подходит.
    fn rank(&self, word: &str) -> Option<(Match, Kin)> {
        let texts = self.texts.iter();
        texts
            .filter_map(|(kin, text)| Some((compare(text, word)?, *kin)))
            .min()
    }
}

fn plain(text: &str) -> String {
    text.trim().to_lowercase().replace('ё', "е")
}

fn compare(text: &str, word: &str) -> Option<Match> {
    let mut words = text.split(not_letter);
    if text == word {
        Some(Match::Whole)
    } else if text.starts_with(word) {
        Some(Match::Start)
    } else if words.any(|known| known.starts_with(word)) {
        Some(Match::WordStart)
    } else if word.chars().count() >= LONG && text.contains(word) {
        Some(Match::Inside)
    } else {
        stems(word)
            .any(|stem| text.split(not_letter).any(|known| known.starts_with(stem)))
            .then_some(Match::Stem)
    }
}

fn not_letter(letter: char) -> bool {
    !letter.is_alphanumeric()
}

/// Слово без одной и без двух последних букв — без окончания. Короткие слова
/// не укорачиваются: они подошли бы ко всему подряд.
fn stems(word: &str) -> impl Iterator<Item = &str> {
    let letters = word.chars().count();
    let cut = move |dropped: usize| {
        let (end, _) = word.char_indices().nth(letters - dropped)?;
        Some(&word[..end])
    };
    let dropped = (1..=ENDING).filter(move |dropped| letters >= STEM + dropped);
    dropped.filter_map(cut)
}

/// Как ещё называют знак.
fn sign_names(icon: Icon) -> impl Iterator<Item = String> {
    let titles = Language::ALL.map(|language| signs::icon_in(language, icon).to_owned());
    let words = library::words(icon).map(|word| word.replace('-', " "));
    titles.into_iter().chain(words)
}

/// Всё, что можно найти в теме.
pub fn entries(project: &Project) -> Vec<Entry> {
    let panels = Panel::ALL.into_iter().flat_map(|panel| {
        let design = project.panels.get(&panel);
        design.into_iter().flat_map(move |design| {
            let elements = design.elements.iter().map(|element| &element.id);
            let groups = design.groups.iter().map(|group| &group.id);
            elements
                .chain(groups)
                .map(move |id| item(design, panel, id))
        })
    });
    let buttons = window_images().map(|known| {
        let sign = art::window_icon(known.name);
        let aliases = sign.into_iter().flat_map(sign_names);
        Entry::new(
            Place::Button(known.name),
            |language| signs::window_image_in(language, known.name),
            |language| window(language, known.window),
            std::iter::once(known.name.to_owned()).chain(aliases),
        )
    });
    let colors = color_keys().iter().filter_map(|key| {
        let (russian, english) = key.names.as_ref()?;
        Some(Entry::new(
            Place::Color(&key.key),
            |language| language.choose(russian, english).clone(),
            |language| signs::area_in(language, key.area),
            [key.key.clone()],
        ))
    });
    panels.chain(buttons).chain(colors).collect()
}

fn window(language: Language, window: Window) -> &'static str {
    signs::window_in(language, window)
}

fn item(design: &Design, panel: Panel, id: &str) -> Entry {
    let images = catalog::element(panel, id).map_or(&[][..], |element| element.images);
    let images: Vec<String> = images.iter().map(|image| image.name.to_owned()).collect();
    let mut icons: Vec<Icon> = art::buttons()
        .filter(|button| images.iter().any(|image| image == button.image))
        .map(|button| button.icon)
        .collect();
    icons.dedup();
    let aliases = icons.into_iter().flat_map(sign_names);
    Entry::new(
        Place::Item(panel, id.to_owned()),
        |language| names::item_in(language, design, panel, id),
        |language| names::panel_in(language, panel),
        images.into_iter().chain(aliases),
    )
}

/// Подходящие под все слова, ближайшие — первыми. Из равных выше те, что стоят
/// на показанной панели.
pub fn search<'a>(entries: &'a [Entry], text: &str, shown: Panel) -> Vec<&'a Entry> {
    let text = plain(text);
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let ranked = entries.iter().filter_map(|entry| {
        let ranks: Option<Vec<_>> = words.iter().map(|word| entry.rank(word)).collect();
        // Общую точность задаёт худшее из слов.
        let rank = ranks?.into_iter().max()?;
        let is_far = !matches!(entry.place, Place::Item(panel, _) if panel == shown);
        Some(((rank, is_far), entry))
    });
    let mut ranked: Vec<_> = ranked.collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, entry)| entry).collect()
}

impl Editor {
    /// Открывает найденное для правки.
    fn go_to(mut self, place: &Place) {
        match place {
            Place::Item(panel, id) => {
                if self.stage.peek().whole {
                    self.focus(*panel, 0);
                } else {
                    self.show(*panel);
                }
                self.select(vec![id.clone()]);
                self.tab.set(Tab::Look);
            }
            Place::Button(name) => {
                if !self.stage.peek().whole {
                    self.show_page(Page::Buttons);
                }
                self.focus_button(name);
            }
            Place::Color(key) => {
                if !self.stage.peek().whole {
                    self.show_page(Page::Colors);
                }
                self.focus_color(key);
            }
        }
        self.reveal.set(true);
    }

    fn is_shown(&self, place: &Place) -> bool {
        let stage = self.stage.read();
        match place {
            Place::Item(panel, id) => {
                let is_open = stage.page == Page::Panel && stage.panel == *panel;
                is_open && self.selection.read().as_slice() == [id.as_str()]
            }
            Place::Button(name) => {
                stage.page == Page::Buttons && self.picture.read().as_deref() == Some(*name)
            }
            Place::Color(key) => stage.page == Page::Colors && self.search.read().key == Some(*key),
        }
    }
}

/// Поле поиска над панелями. `text` общий с левой колонкой: пока он не пуст,
/// вместо панелей видны результаты.
#[component]
pub fn Finder(text: Signal<String>) -> Element {
    let mut editor = editor();
    let name = t("Найти элемент", "Find an element");
    rsx! {
        div { class: "finder",
            Input {
                name,
                title: "Ctrl+F",
                placeholder: t("Найти: mute, соло, сетка…", "Find: mute, solo, grid…"),
                value: text(),
                onmounted: move |event: MountedEvent| editor.finder.set(Some(event.data())),
                oninput: move |typed| text.set(typed),
                onkeydown: move |event: KeyboardEvent| match event.key() {
                    Key::Enter => {
                        let entries = entries(editor.document.peek().project());
                        let shown = editor.stage.peek().panel;
                        let first = search(&entries, &text.peek(), shown).first().map(|entry| entry.place.clone());
                        if let Some(first) = first {
                            editor.go_to(&first);
                        }
                    }
                    Key::Escape => text.set(String::new()),
                    _ => {}
                },
            }
            if !text.read().is_empty() {
                icon::IconButton {
                    name: t("Очистить поиск", "Clear the search"),
                    drawing: icon::RESET,
                    onclick: move |()| text.set(String::new()),
                }
            }
        }
    }
}

#[component]
pub fn Results(text: Signal<String>) -> Element {
    let editor = editor();
    let entries = use_memo(move || entries(editor.document.read().project()));
    let entries = entries.read();
    // Порядок не должен прыгать, пока по списку ходят: ближней считается панель,
    // которая была открыта, когда ввели слово.
    let shown = use_memo(move || {
        let _ = text.read();
        editor.stage.peek().panel
    });
    let found = search(&entries, &text.read(), shown());
    if found.is_empty() {
        return rsx! {
            p { class: "hint",
                {t(
                    "Ничего не нашлось. Попробуйте другое слово: «запись», «grid», «громкость».",
                    "Nothing found. Try another word, for example: record, grid, volume.",
                )}
            }
        };
    }
    let language = LANGUAGE();
    rsx! {
        ul { class: "layers found", "aria-label": t("Найденное", "Found"),
            for entry in found {
                li { key: "{entry.place:?}",
                    button {
                        class: "name",
                        "aria-pressed": "{editor.is_shown(&entry.place)}",
                        onclick: {
                            let place = entry.place.clone();
                            move |_| editor.go_to(&place)
                        },
                        {entry.name(language).to_owned()}
                        small { {entry.home(language)} }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use catalog::Panel;
    use project::Project;

    use super::*;
    use crate::text::Language;

    fn found(text: &str, shown: Panel) -> Vec<Place> {
        let entries = entries(&Project::starter());
        let found = search(&entries, text, shown).into_iter();
        found.map(|entry| entry.place.clone()).collect()
    }

    fn item(panel: Panel, id: &str) -> Place {
        Place::Item(panel, id.to_owned())
    }

    #[test]
    fn a_button_is_found_in_either_language() {
        for text in ["mute", "Мьют", "мьют", "  MUTE "] {
            assert_eq!(
                found(text, Panel::Track)[0],
                item(Panel::Track, "mute"),
                "{text}"
            );
        }
        // Название — на языке окна.
        let entries = entries(&Project::starter());
        let mute = search(&entries, "mute", Panel::Track)[0];
        assert_eq!(mute.name(Language::Russian), "Мьют");
        assert_eq!(mute.name(Language::English), "Mute");
        assert_eq!(mute.home(Language::Russian), "Треки");
    }

    #[test]
    fn the_shown_panel_comes_first() {
        assert_eq!(found("mute", Panel::Mixer)[0], item(Panel::Mixer, "mute"));
        let all = found("mute", Panel::Mixer);
        let panels = [Panel::Track, Panel::MasterTrack, Panel::MasterMixer];
        assert!(
            panels
                .iter()
                .all(|panel| all.contains(&item(*panel, "mute")))
        );
        assert!(all.contains(&Place::Button("item_mute_on")));
    }

    #[test]
    fn a_place_narrows_the_search() {
        let all = found("мьют мастер", Panel::Track);
        let master = [Panel::MasterTrack, Panel::MasterMixer];
        assert!(!all.is_empty());
        let is_master =
            |place: &Place| matches!(place, Place::Item(panel, _) if master.contains(panel));
        assert!(all.iter().all(is_master), "{all:?}");
    }

    #[test]
    fn signs_and_file_names_are_known_too() {
        // Обычное слово, имя файла REAPER и начало слова.
        assert_eq!(
            found("дискета", Panel::Track)[0],
            Place::Button("toolbar_save")
        );
        assert_eq!(
            found("toolbar_grid_on", Panel::Track),
            [Place::Button("toolbar_grid_on")]
        );
        assert_eq!(
            found("track_mute_on", Panel::Track)[0],
            item(Panel::Track, "mute")
        );
        assert!(found("громк", Panel::Track).contains(&item(Panel::Track, "volume")));
    }

    #[test]
    fn a_word_in_another_case_is_found() {
        // В названии — «Фейдер скорости», а ищут обычно «скорость».
        let fader = item(Panel::Transport, "rate.fader");
        assert!(found("скорость", Panel::Transport).contains(&fader));
        assert!(found("скоростью", Panel::Transport).contains(&fader));
        // Точное название всё равно первое.
        assert_eq!(
            found("скорость", Panel::Transport)[0],
            item(Panel::Transport, "rate")
        );
        // Короткое слово без окончания подошло бы ко всему подряд.
        assert!(!found("мьют", Panel::Track).is_empty());
        assert!(
            found("поле", Panel::Track)
                .iter()
                .all(|place| *place != item(Panel::Track, "mute"))
        );
    }

    #[test]
    fn a_closer_name_wins() {
        // «Соло» точнее, чем «Защита от соло» и кнопки, где соло — одно из слов.
        assert_eq!(found("соло", Panel::Track)[0], item(Panel::Track, "solo"));
        assert_eq!(
            found("play", Panel::Track)[0],
            item(Panel::Transport, "play")
        );
    }

    #[test]
    fn nothing_is_found_for_nothing() {
        assert!(found("", Panel::Track).is_empty());
        assert!(found("   ", Panel::Track).is_empty());
        assert!(found("абракадабра", Panel::Track).is_empty());
        assert!(found("mute абракадабра", Panel::Track).is_empty());
    }

    #[test]
    fn every_element_can_be_found_by_its_name() {
        let entries = entries(&library::showcase());
        for entry in &entries {
            for language in Language::ALL {
                let name = entry.name(language);
                let all = search(&entries, name, Panel::Track);
                assert!(all.iter().any(|found| found.place == entry.place), "{name}");
            }
        }
    }
}
