//! Каталог Iconify: поиск иконок и скачивание наборов.
//!
//! Запрос уходит только по действию пользователя и содержит одни слова поиска
//! и имена иконок. Берутся наборы со свободными лицензиями; автор и лицензия
//! записываются в проект вместе с рисунком.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use project::{Art, Credit, File};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::{SignSet, Signs};

pub const ICONIFY: &str = "https://api.iconify.design";

/// Одноцветные наборы, в которых ищет программа: MIT, ISC и Apache 2.0.
const SETS: &str = "lucide,tabler,ph,material-symbols,mingcute,iconoir";
const FOUND_LIMIT: &str = "60";
const TIMEOUT: Duration = Duration::from_secs(15);
/// Сторона сетки, если набор её не назвал.
const GRID: f32 = 16.0;
/// Какую часть сетки с каждого края иконки оставляют пустой. Без этого поля
/// они получаются мельче встроенных знаков.
const PADDING: f32 = 1.0 / 16.0;

#[derive(Debug, thiserror::Error)]
pub enum IconError {
    #[error("каталог иконок недоступен: {0}")]
    Offline(String),
    #[error("каталог иконок ответил ошибкой {0}")]
    Refused(u16),
    #[error("ответ каталога иконок не разобрать: {0}")]
    BadAnswer(String),
}

/// Иконка, найденная в каталоге.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// Набор и имя: `lucide:save`.
    pub id: String,
    pub file: File,
    pub credit: Credit,
}

impl Found {
    /// Добавляет рисунок в проект и возвращает имя, под которым он записан.
    pub fn put(&self, art: &mut Art) -> String {
        let (set, name) = self.id.split_once(':').unwrap_or(("", &self.id));
        let file = format!("{set}/{name}.svg");
        art.files.insert(file.clone(), self.file.clone());
        art.credits.insert(set.to_owned(), self.credit.clone());
        file
    }
}

pub struct Iconify {
    address: String,
    agent: Agent,
}

impl Iconify {
    pub fn new(address: &str) -> Self {
        // Сертификаты и шифрование — системные, как у браузера.
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .tls_config(tls);
        Self {
            address: address.to_owned(),
            agent: config.build().into(),
        }
    }

    /// Ищет иконки по слову. Слова каталога — английские.
    pub fn search(&self, words: &str) -> Result<Vec<Found>, IconError> {
        #[derive(Deserialize)]
        struct Answer {
            icons: Vec<String>,
            #[serde(default)]
            collections: BTreeMap<String, Collection>,
        }
        let query = [("query", words), ("limit", FOUND_LIMIT), ("prefixes", SETS)];
        let answer: Answer = self.get("search", &query)?;
        let ids = answer.icons.iter().filter_map(|id| id.split_once(':'));
        let ids: Vec<(&str, &str)> = ids.collect();
        let mut drawings = BTreeMap::new();
        for set in ids.iter().map(|(set, _)| *set).collect::<BTreeSet<_>>() {
            let names = ids.iter().filter(|(known, _)| *known == set);
            let names: Vec<&str> = names.map(|(_, name)| *name).collect();
            drawings.insert(set, self.drawings(set, &names)?);
        }
        let found = ids.iter().filter_map(|(set, name)| {
            let collection = answer.collections.get(*set);
            Some(Found {
                id: format!("{set}:{name}"),
                file: drawings.get(set)?.svg(name)?,
                credit: collection.map(Collection::credit).unwrap_or_default(),
            })
        });
        Ok(found.collect())
    }

    /// Скачивает набор целиком. Знаки, для которых иконки в каталоге не
    /// нашлось, останутся встроенными.
    pub fn signs(&self, set: &SignSet) -> Result<Signs, IconError> {
        let known: BTreeMap<String, Collection> =
            self.get("collections", &[("prefixes", set.id)])?;
        let names: BTreeSet<&str> = set.names().map(|(_, name)| name).collect();
        let drawings = self.drawings(set.id, &names.into_iter().collect::<Vec<_>>())?;
        let files = set
            .names()
            .filter_map(|(icon, name)| Some((icon, drawings.svg(name)?)));
        Ok(Signs {
            set: set.id.to_owned(),
            credit: known
                .get(set.id)
                .map(Collection::credit)
                .unwrap_or_default(),
            files: files.collect(),
        })
    }

    fn drawings(&self, set: &str, names: &[&str]) -> Result<Drawings, IconError> {
        self.get(&format!("{set}.json"), &[("icons", &names.join(","))])
    }

    fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, IconError> {
        let request = self.agent.get(format!("{}/{path}", self.address));
        let answer = request.query_pairs(query.iter().copied()).call();
        let mut answer = answer.map_err(|error| match error {
            ureq::Error::StatusCode(status) => IconError::Refused(status),
            error => IconError::Offline(error.to_string()),
        })?;
        let text = answer.body_mut().read_to_string();
        let text = text.map_err(|error| IconError::Offline(error.to_string()))?;
        serde_json::from_str(&text).map_err(|error| IconError::BadAnswer(error.to_string()))
    }
}

#[derive(Deserialize)]
struct Collection {
    #[serde(default)]
    name: String,
    #[serde(default)]
    author: Link,
    #[serde(default)]
    license: Link,
}

/// Имя автора или лицензии со ссылкой.
#[derive(Default, Deserialize)]
struct Link {
    #[serde(default, alias = "name")]
    title: String,
    #[serde(default)]
    url: String,
}

impl Collection {
    fn credit(&self) -> Credit {
        Credit {
            title: self.name.clone(),
            author: self.author.title.clone(),
            license: self.license.title.clone(),
            link: self.license.url.clone(),
        }
    }
}

/// Часть набора в формате IconifyJSON.
#[derive(Deserialize)]
struct Drawings {
    #[serde(default)]
    icons: BTreeMap<String, Drawing>,
    #[serde(default)]
    aliases: BTreeMap<String, Alias>,
    #[serde(flatten)]
    frame: Frame,
}

#[derive(Deserialize)]
struct Drawing {
    body: String,
    #[serde(flatten)]
    frame: Frame,
    #[serde(flatten)]
    turn: Turn,
}

/// Другое имя рисунка: он может быть отражён или повёрнут.
#[derive(Deserialize)]
struct Alias {
    parent: String,
    #[serde(flatten)]
    turn: Turn,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default)]
struct Frame {
    left: Option<f32>,
    top: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Turn {
    h_flip: bool,
    v_flip: bool,
    /// В четвертях оборота.
    rotate: u8,
}

impl Turn {
    fn and(self, other: Self) -> Self {
        Self {
            h_flip: self.h_flip != other.h_flip,
            v_flip: self.v_flip != other.v_flip,
            rotate: (self.rotate + other.rotate) % 4,
        }
    }
}

impl Drawings {
    /// Готовый SVG. `None` — рисунка с этим именем в ответе нет.
    fn svg(&self, name: &str) -> Option<File> {
        let mut turn = Turn::default();
        let mut name = name;
        // Цепочка имён не длиннее их числа, даже если каталог её замкнул.
        for _ in 0..=self.aliases.len() {
            if let Some(drawing) = self.icons.get(name) {
                return Some(self.build(drawing, turn.and(drawing.turn)));
            }
            let alias = self.aliases.get(name)?;
            turn = turn.and(alias.turn);
            name = &alias.parent;
        }
        None
    }

    fn build(&self, drawing: &Drawing, turn: Turn) -> File {
        let side =
            |own: Option<f32>, common: Option<f32>, default: f32| own.or(common).unwrap_or(default);
        let (own, common) = (drawing.frame, self.frame);
        let (left, top) = (
            side(own.left, common.left, 0.0),
            side(own.top, common.top, 0.0),
        );
        let (width, height) = (
            side(own.width, common.width, GRID),
            side(own.height, common.height, GRID),
        );
        let (x, y) = (left + width / 2.0, top + height / 2.0);
        let flip = |is_flipped: bool| if is_flipped { -1 } else { 1 };
        let transform = format!(
            "translate({x} {y}) rotate({}) scale({} {}) translate({} {})",
            u32::from(turn.rotate) * 90,
            flip(turn.h_flip),
            flip(turn.v_flip),
            -x,
            -y,
        );
        let (inset_x, inset_y) = (width * PADDING, height * PADDING);
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" \
             xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"{} {} {} {}\">\
             <g transform=\"{transform}\">{}</g></svg>",
            left + inset_x,
            top + inset_y,
            width - inset_x * 2.0,
            height - inset_y * 2.0,
            drawing.body
        );
        File::new(svg.into_bytes())
    }
}
