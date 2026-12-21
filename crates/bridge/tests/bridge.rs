//! Обмен со скриптом в REAPER. Сам REAPER заменён функцией.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bridge::{Bridge, BridgeError, Runner};

/// Запускает вместо REAPER функцию: она получает запрос и пишет ответ.
struct Fake<F>(RefCell<F>);

impl<F: FnMut(&Path, Request)> Runner for Fake<F> {
    fn run(&self, script: &Path) -> Result<(), BridgeError> {
        assert!(
            fs::read_to_string(script)
                .unwrap()
                .contains("OpenColorThemeFile")
        );
        let dir = script.parent().unwrap();
        let text = fs::read_to_string(dir.join("request.txt")).unwrap();
        let field = |name: &str| {
            let line = text
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{name}=")));
            line.unwrap_or_default().to_owned()
        };
        let request = Request {
            id: field("id"),
            command: field("command"),
            theme: field("theme"),
        };
        (self.0.borrow_mut())(dir, request);
        Ok(())
    }
}

struct Request {
    id: String,
    command: String,
    theme: String,
}

fn reply(dir: &Path, id: &str, body: &str) {
    fs::write(
        dir.join(format!("result-{id}.txt")),
        format!("{body}\nend=1\n"),
    )
    .unwrap();
}

fn bridge<F: FnMut(&Path, Request)>(dir: &Path, reaper: F) -> Bridge<Fake<F>> {
    Bridge::new(Fake(RefCell::new(reaper)), dir, Duration::from_millis(200)).unwrap()
}

#[test]
fn info_describes_the_running_reaper() {
    let dir = tempfile::tempdir().unwrap();
    let bridge = bridge(dir.path(), |dir, request| {
        assert_eq!(request.command, "info");
        reply(
            dir,
            &request.id,
            "status=ok\nversion=7.84/x64\nresources=C:\\Моя папка\\REAPER\ntheme=C:\\a=b.ReaperTheme",
        );
    });
    let info = bridge.info().unwrap();
    assert_eq!(info.version, "7.84/x64");
    assert_eq!(
        info.color_themes(),
        PathBuf::from("C:\\Моя папка\\REAPER").join("ColorThemes")
    );
    assert_eq!(info.theme, PathBuf::from("C:\\a=b.ReaperTheme"));
}

#[test]
fn open_theme_sends_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let bridge = bridge(dir.path(), |dir, request| {
        assert_eq!(
            (request.command.as_str(), request.theme.as_str()),
            ("open", "C:\\Тема.ReaperTheme")
        );
        reply(
            dir,
            &request.id,
            "status=ok\nversion=7\nresources=r\ntheme=C:\\Тема.ReaperTheme",
        );
    });
    bridge
        .open_theme(Path::new("C:\\Тема.ReaperTheme"))
        .unwrap();
}

#[test]
fn refusal_carries_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let bridge = bridge(dir.path(), |dir, request| {
        reply(
            dir,
            &request.id,
            "status=error\nmessage=файл темы не найден",
        );
    });
    let error = bridge.open_theme(Path::new("нет")).unwrap_err();
    assert!(
        matches!(&error, BridgeError::Refused(reason) if reason == "файл темы не найден"),
        "{error:?}"
    );
}

#[test]
fn silence_ends_with_timeout() {
    let dir = tempfile::tempdir().unwrap();
    let bridge = bridge(dir.path(), |_, _| {});
    let started = Instant::now();
    assert!(matches!(bridge.info(), Err(BridgeError::NoAnswer)));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn unfinished_and_foreign_answers_are_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let bridge = bridge(dir.path(), |dir, request| {
        reply(dir, "0", "status=ok\nversion=old\nresources=r\ntheme=t");
        fs::write(
            dir.join(format!("result-{}.txt", request.id)),
            "status=ok\nversion=7",
        )
        .unwrap();
    });
    assert!(matches!(bridge.info(), Err(BridgeError::NoAnswer)));
}

#[test]
fn every_request_has_its_own_id_and_leaves_no_files() {
    let dir = tempfile::tempdir().unwrap();
    let ids = RefCell::new(Vec::new());
    let bridge = bridge(dir.path(), |dir, request| {
        reply(
            dir,
            &request.id,
            "status=ok\nversion=7\nresources=r\ntheme=t",
        );
        ids.borrow_mut().push(request.id);
    });
    bridge.info().unwrap();
    bridge.info().unwrap();
    assert_ne!(ids.borrow()[0], ids.borrow()[1]);
    let names = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name());
    assert_eq!(names.collect::<Vec<_>>(), ["reaforge_bridge.lua"]);
}

/// REAPER, который отвечает только после нескольких обращений.
struct Loading {
    attempts: Cell<u32>,
    ready_after: u32,
}

impl Runner for Loading {
    fn run(&self, script: &Path) -> Result<(), BridgeError> {
        self.attempts.set(self.attempts.get() + 1);
        if self.attempts.get() <= self.ready_after {
            return Err(BridgeError::StillLoading);
        }
        let dir = script.parent().unwrap();
        let request = fs::read_to_string(dir.join("request.txt")).unwrap();
        let id = request.lines().next().unwrap().strip_prefix("id=").unwrap();
        reply(dir, id, "status=ok\nversion=7\nresources=r\ntheme=t");
        Ok(())
    }
}

#[test]
fn waits_while_reaper_is_loading() {
    let dir = tempfile::tempdir().unwrap();
    let loading = |ready_after| {
        let runner = Loading {
            attempts: Cell::new(0),
            ready_after,
        };
        Bridge::new(runner, dir.path(), Duration::from_millis(200)).unwrap()
    };
    assert_eq!(loading(3).info().unwrap().version, "7");
    assert!(matches!(
        loading(u32::MAX).info(),
        Err(BridgeError::StillLoading)
    ));
}
