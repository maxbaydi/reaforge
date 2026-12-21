//! Свои иконки: по имени файла понятно, какой знак он заменяет.
//!
//! Имя сверяется со знаками темы, с их обычными названиями на двух языках, с
//! наборами каталога и с картинками REAPER. Размеры, начертания и слова вроде
//! `icon` в имени не мешают.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use project::{Art, File, Glyph, Icon, Picture};

use crate::SIGN_SETS;

const WORDS: &str = include_str!("../assets/words.txt");
/// Папка своих иконок внутри проекта.
pub const OWN: &str = "own";

const PREFIXES: [&str; 6] = ["ic", "icon", "icons", "btn", "button", "sign"];
const STYLES: [&str; 13] = [
    "outline", "outlined", "rounded", "round", "sharp", "fill", "filled", "solid", "regular",
    "bold", "light", "thin", "duotone",
];
const ON: [&str; 6] = ["on", "active", "enabled", "sel", "selected", "вкл"];
const OFF: [&str; 5] = ["off", "inactive", "disabled", "normal", "выкл"];

/// Что меняет файл.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Знаки темы: они сменятся на всех кнопках.
    Signs(Vec<Icon>),
    /// Те же знаки, но только у включённых или только у выключенных кнопок.
    State(Vec<Icon>, bool),
    /// Одна картинка REAPER.
    Image(String),
}

impl Purpose {
    /// Назначение файла с таким именем; расширение в имя не входит.
    pub fn of(name: &str) -> Option<Self> {
        rated(name).map(|(purpose, _)| purpose)
    }

    /// Кладёт иконку в проект на своё место.
    pub fn put(&self, file: File, art: &mut Art) {
        let extension = if file.svg().is_some() { "svg" } else { "png" };
        let mut keep = |name: &str| {
            let name = format!("{OWN}/signs/{name}.{extension}");
            art.files.insert(name.clone(), file.clone());
            name
        };
        match self {
            Self::Signs(icons) => {
                for icon in icons {
                    let name = keep(icon.name());
                    art.signs.insert(*icon, name);
                }
            }
            Self::State(icons, wanted) => {
                let state = if *wanted { ON[0] } else { OFF[0] };
                for icon in icons {
                    let glyph = Glyph::File(keep(&format!("{}-{state}", icon.name())));
                    let buttons = art::buttons();
                    for button in buttons.filter(|known| known.icon == *icon) {
                        if button.is_on == *wanted {
                            set(&mut art.images, button.image, &glyph);
                        }
                    }
                }
            }
            Self::Image(image) => {
                let glyph = Glyph::File(keep(image));
                set(&mut art.images, image, &glyph);
            }
        }
        // Прежняя иконка могла быть другого вида: `mute.png` вместо `mute.svg`.
        art.tidy();
    }
}

fn set(images: &mut BTreeMap<String, Picture>, image: &str, glyph: &Glyph) {
    images.entry(image.to_owned()).or_default().glyph = Some(glyph.clone());
}

/// Слова, которыми называют знак, кроме его имени: для имён файлов и поиска.
pub fn words(icon: Icon) -> impl Iterator<Item = &'static str> {
    let own = move |line: &&str| line.split(" | ").next() == Some(icon.name());
    let line = WORDS.lines().find(own);
    let words = line.and_then(|line| line.split_once(" | "));
    words.into_iter().flat_map(|(_, words)| words.split(", "))
}

/// Файлы, разобранные по знакам.
#[derive(Clone, Debug, PartialEq)]
pub struct Sorted<T> {
    pub chosen: Vec<(T, Purpose)>,
    /// Имя не понято, или для того же знака нашёлся файл точнее.
    pub unused: Vec<T>,
}

/// Распределяет файлы по знакам. Если на один знак их несколько, остаётся тот,
/// чьё имя ближе.
pub fn sort_out<T>(files: Vec<(String, T)>) -> Sorted<T> {
    let rated: Vec<_> = files.iter().map(|(name, _)| rated(name)).collect();
    let mut best: BTreeMap<Icon, (usize, usize)> = BTreeMap::new();
    for (at, known) in rated.iter().enumerate() {
        if let Some((Purpose::Signs(icons), rank)) = known {
            for icon in icons {
                let place = best.entry(*icon).or_insert((*rank, at));
                *place = (*place).min((*rank, at));
            }
        }
    }
    let mut sorted = Sorted {
        chosen: Vec::new(),
        unused: Vec::new(),
    };
    for (at, ((_, file), known)) in files.into_iter().zip(rated).enumerate() {
        let purpose = known.map(|(purpose, _)| match purpose {
            Purpose::Signs(mut icons) => {
                icons.retain(|icon| best[icon].1 == at);
                Purpose::Signs(icons)
            }
            other => other,
        });
        match purpose {
            Some(purpose) if purpose != Purpose::Signs(Vec::new()) => {
                sorted.chosen.push((file, purpose));
            }
            _ => sorted.unused.push(file),
        }
    }
    sorted
}

/// Известное имя: знаки и то, насколько имя им близко. Меньше — ближе.
type Known = (Vec<Icon>, usize);

struct Names {
    signs: BTreeMap<String, Known>,
    images: BTreeMap<String, &'static str>,
}

static NAMES: LazyLock<Names> = LazyLock::new(|| {
    let mut signs: BTreeMap<String, Known> = BTreeMap::new();
    let own = Icon::ALL.map(|icon| (icon.name().to_owned(), icon));
    let common = Icon::ALL.into_iter();
    let common = common.flat_map(|icon| words(icon).map(move |word| (key(word), icon)));
    let sets = SIGN_SETS.iter().flat_map(|set| set.names());
    let sets = sets.flat_map(|(icon, name)| {
        let name = key(name);
        [(without_style(&name).to_owned(), icon), (name, icon)]
    });
    let ranks: [Vec<(String, Icon)>; 3] = [own.into(), common.collect(), sets.collect()];
    for (rank, names) in ranks.into_iter().enumerate() {
        for (name, icon) in names {
            let (icons, known) = signs.entry(name).or_insert((Vec::new(), rank));
            // Имя, занятое более близким смыслом, остаётся за ним.
            if *known == rank && !icons.contains(&icon) {
                icons.push(icon);
            }
        }
    }
    let images = art::buttons().map(|button| (key(button.image), button.image));
    Names {
        signs,
        images: images.collect(),
    }
});

/// Имя без разницы в регистре, разделителях и букве «ё».
fn key(name: &str) -> String {
    let name = name.to_lowercase().replace('ё', "е");
    let words = name.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join("-")
}

fn without_style(name: &str) -> &str {
    let mut left = name;
    while let Some((rest, last)) = left.rsplit_once('-')
        && STYLES.contains(&last)
    {
        left = rest;
    }
    left
}

fn is_number(word: &str) -> bool {
    word.bytes().all(|letter| letter.is_ascii_digit())
}

/// Размер вроде `24px`, `24dp` или `2x`. Дальше в имени — только настройки
/// рисунка.
fn is_size(word: &str) -> bool {
    let units = ["px", "dp", "pt", "x"];
    let mut numbers = units.iter().filter_map(|unit| word.strip_suffix(unit));
    numbers.any(|number| !number.is_empty() && is_number(number))
}

/// Имя без размеров, начертаний и служебных слов.
fn plain(name: &str) -> String {
    let words: Vec<&str> = name.split('-').collect();
    let end = words.iter().position(|word| is_size(word));
    let mut words = &words[..end.unwrap_or(words.len())];
    let is_extra = |word: &str| PREFIXES.contains(&word);
    while let [first, rest @ ..] = words
        && is_extra(first)
    {
        words = rest;
    }
    while let [rest @ .., last] = words
        && (is_extra(last) || STYLES.contains(last) || is_number(last))
    {
        words = rest;
    }
    words.join("-")
}

fn rated(name: &str) -> Option<(Purpose, usize)> {
    let name = key(name);
    if let Some(image) = NAMES.images.get(&name) {
        return Some((Purpose::Image((*image).to_owned()), 0));
    }
    let plain_name = plain(&name);
    let known = [&name, &plain_name].into_iter();
    if let Some((icons, rank)) = known.filter_map(|name| NAMES.signs.get(name)).next() {
        return Some((Purpose::Signs(icons.clone()), *rank));
    }
    let (rest, state) = plain_name.rsplit_once('-')?;
    let is_on = match state {
        state if ON.contains(&state) => true,
        state if OFF.contains(&state) => false,
        _ => return None,
    };
    let (icons, rank) = NAMES.signs.get(&plain(rest))?;
    let purpose = match has_states(icons) {
        true => Purpose::State(icons.clone(), is_on),
        // Включённой такая кнопка не бывает, и состояние ничего не уточняет.
        false => Purpose::Signs(icons.clone()),
    };
    Some((purpose, *rank))
}

/// Есть ли кнопки с этими знаками и включённые, и выключенные.
fn has_states(icons: &[Icon]) -> bool {
    let buttons = art::buttons().filter(|button| icons.contains(&button.icon));
    let states: BTreeSet<bool> = buttons.map(|button| button.is_on).collect();
    states.len() > 1
}
