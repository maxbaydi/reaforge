//! Запрос скрипту в REAPER и его ответ через файлы.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io, thread};

use crate::view::{self, Step};

const SCRIPT: &str = include_str!("../lua/reaforge_bridge.lua");
const SCRIPT_NAME: &str = "reaforge_bridge.lua";
const REQUEST_NAME: &str = "request.txt";
const COLOR_THEMES: &str = "ColorThemes";

/// Как часто проверяется, готов ли ответ.
const POLL_INTERVAL: Duration = Duration::from_millis(15);

/// Как часто проверяется, загрузился ли REAPER.
const LOADING_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("REAPER не запущен")]
    NotRunning,
    #[error("REAPER ещё загружается")]
    StillLoading,
    #[error("REAPER не ответил — возможно, в нём открыто окно с вопросом")]
    NoAnswer,
    #[error("REAPER отказал: {0}")]
    Refused(String),
    #[error("не удалось связаться с REAPER через {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
}

/// Передаёт скрипт на выполнение открытому REAPER.
pub trait Runner {
    fn run(&self, script: &Path) -> Result<(), BridgeError>;
}

/// Открытый REAPER.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReaperInfo {
    pub version: String,
    /// Папка настроек: у переносной установки она своя.
    pub resources: PathBuf,
    /// Файл текущей темы.
    pub theme: PathBuf,
}

impl ReaperInfo {
    pub fn color_themes(&self) -> PathBuf {
        self.resources.join(COLOR_THEMES)
    }
}

#[derive(Debug)]
pub struct Bridge<R> {
    runner: R,
    dir: PathBuf,
    timeout: Duration,
    next_id: AtomicU64,
}

impl<R: Runner> Bridge<R> {
    /// `dir` — рабочая папка обмена; создаётся, если её нет.
    pub fn new(runner: R, dir: &Path, timeout: Duration) -> Result<Self, BridgeError> {
        fs::create_dir_all(dir).map_err(io_error(dir))?;
        let script = dir.join(SCRIPT_NAME);
        fs::write(&script, SCRIPT).map_err(io_error(&script))?;
        // Номера не повторяются и после перезапуска редактора: опоздавший ответ
        // прошлого сеанса не примется за новый.
        let started = SystemTime::now().duration_since(UNIX_EPOCH);
        let first_id = started.unwrap_or_default().as_millis() as u64;
        Ok(Self {
            runner,
            dir: dir.to_path_buf(),
            timeout,
            next_id: AtomicU64::new(first_id),
        })
    }

    pub fn info(&self) -> Result<ReaperInfo, BridgeError> {
        self.request("info", "").map(info)
    }

    /// Включает тему или перечитывает её, если она уже включена.
    pub fn open_theme(&self, theme: &Path) -> Result<ReaperInfo, BridgeError> {
        let theme = format!("theme={}\n", theme.display());
        self.request("open", &theme).map(info)
    }

    /// Доводит настройки вида REAPER до этих значений. Возвращает шаги, которые
    /// вернут прежние значения: только для того, что изменилось.
    pub fn set_view(&self, steps: &[Step]) -> Result<Vec<Step>, BridgeError> {
        if steps.is_empty() {
            return Ok(Vec::new());
        }
        let view = format!("view={}\n", view::write(steps));
        let mut answer = self.request("view", &view)?;
        let undo = answer.remove("undo").unwrap_or_default();
        view::read(&undo).ok_or_else(|| BridgeError::Refused(format!("непонятный ответ: {undo}")))
    }

    /// Передаёт команду и её поля — строки `имя=значение`.
    fn request(&self, command: &str, fields: &str) -> Result<Answer, BridgeError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let request = self.dir.join(REQUEST_NAME);
        let result = self.dir.join(format!("result-{id}.txt"));
        let text = format!("id={id}\ncommand={command}\n{fields}");
        fs::write(&request, text).map_err(io_error(&request))?;

        let deadline = Instant::now() + self.timeout;
        let answer = self
            .send(deadline)
            .and_then(|()| Self::wait(&result, deadline));
        // Файлы обмена одноразовые; если удалить не вышло, они не помешают.
        let _ = fs::remove_file(&request);
        let _ = fs::remove_file(&result);
        accepted(answer?)
    }

    /// Передаёт скрипт; если REAPER ещё загружается, ждёт его.
    fn send(&self, deadline: Instant) -> Result<(), BridgeError> {
        let script = self.dir.join(SCRIPT_NAME);
        loop {
            match self.runner.run(&script) {
                Err(BridgeError::StillLoading) if Instant::now() < deadline => {
                    thread::sleep(LOADING_INTERVAL);
                }
                sent => return sent,
            }
        }
    }

    fn wait(result: &Path, deadline: Instant) -> Result<Answer, BridgeError> {
        loop {
            if let Some(answer) = fs::read_to_string(result).ok().and_then(complete) {
                return Ok(answer);
            }
            if Instant::now() >= deadline {
                return Err(BridgeError::NoAnswer);
            }
            thread::sleep(POLL_INTERVAL);
        }
    }
}

type Answer = HashMap<String, String>;

/// Поля ответа, если он дописан до конца.
fn complete(text: String) -> Option<Answer> {
    let body = text.strip_suffix("\nend=1\n")?;
    let fields = body.lines().filter_map(|line| line.split_once('='));
    Some(
        fields
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
    )
}

/// Ответ, если REAPER выполнил команду.
fn accepted(mut answer: Answer) -> Result<Answer, BridgeError> {
    let mut field = |name: &str| answer.remove(name).unwrap_or_default();
    if field("status") != "ok" {
        return Err(BridgeError::Refused(field("message")));
    }
    Ok(answer)
}

fn info(mut answer: Answer) -> ReaperInfo {
    let mut field = |name: &str| answer.remove(name).unwrap_or_default();
    ReaperInfo {
        version: field("version"),
        resources: field("resources").into(),
        theme: field("theme").into(),
    }
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> BridgeError {
    let path = path.to_path_buf();
    move |source| BridgeError::Io { path, source }
}
