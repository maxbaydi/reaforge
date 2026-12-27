//! Готовая тема: применение в открытом REAPER и один файл для других.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bridge::{
    Bridge, BridgeError, InstallError, ReaperProcess, Runner, Step, archive, install, steps,
};
use bundle::BuildError;
use project::Project;

/// Сколько ждать ответа REAPER.
const TIMEOUT: Duration = Duration::from_secs(5);
/// Папка обмена с REAPER.
const EXCHANGE_FOLDER: &str = "reaforge-bridge";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    /// Тема, которая была включена до этого. `None` — эта же самая.
    pub previous: Option<PathBuf>,
    /// Шаги, которые вернут настройки вида REAPER, изменённые темой.
    pub view: Vec<Step>,
}

/// К чему в REAPER можно вернуться: каким он был до применения тем.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Before {
    pub theme: Option<PathBuf>,
    pub view: Vec<Step>,
}

impl Before {
    /// Запоминает, что изменило новое применение. Настройка, которую меняли и
    /// раньше, остаётся с самым первым значением.
    pub fn remember(&mut self, applied: Applied) {
        if applied.previous.is_some() {
            self.theme = applied.previous;
        }
        for step in applied.view {
            if !self.view.iter().any(|known| known.is_about(&step)) {
                self.view.push(step);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.theme.is_none() && self.view.is_empty()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    #[error(transparent)]
    Build(#[from] BuildError),
    #[error(transparent)]
    Install(#[from] InstallError),
    #[error(transparent)]
    Bridge(#[from] BridgeError),
}

/// Ставит тему и включает её в открытом REAPER. Ждёт ответа, поэтому из окна
/// вызывается в отдельном потоке.
pub fn apply(project: &Project) -> Result<Applied, ApplyError> {
    apply_through(&connect()?, project)
}

/// Возвращает тему и настройки вида REAPER, которые были до [`apply`].
pub fn restore(before: &Before) -> Result<(), ApplyError> {
    restore_through(&connect()?, before)
}

/// Собирает тему в один файл `.ReaperThemeZip`.
pub fn export(project: &Project, path: &Path) -> Result<(), ApplyError> {
    archive(&bundle::theme(project)?, path)?;
    Ok(())
}

fn connect() -> Result<Bridge<ReaperProcess>, BridgeError> {
    let folder = std::env::temp_dir().join(EXCHANGE_FOLDER);
    Bridge::new(ReaperProcess::default(), &folder, TIMEOUT)
}

fn apply_through<R: Runner>(bridge: &Bridge<R>, project: &Project) -> Result<Applied, ApplyError> {
    let files = bundle::theme(project)?;
    let before = bridge.info()?;
    let installed = install(&files, &before.color_themes())?;
    bridge.open_theme(&installed.path)?;
    Ok(Applied {
        previous: Some(before.theme).filter(|theme| *theme != installed.path),
        view: bridge.set_view(&steps(&project.view_changes()))?,
    })
}

fn restore_through<R: Runner>(bridge: &Bridge<R>, before: &Before) -> Result<(), ApplyError> {
    if let Some(theme) = &before.theme {
        bridge.open_theme(theme)?;
    }
    bridge.set_view(&before.view)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::rc::Rc;

    use catalog::View;

    use super::*;

    /// Вместо REAPER: запоминает включённую тему и отвечает на запросы.
    struct Fake {
        resources: PathBuf,
        /// Что REAPER отвечает о прежних настройках вида.
        undo: &'static str,
        seen: Rc<Seen>,
    }

    /// Что дошло до REAPER.
    #[derive(Default)]
    struct Seen {
        theme: RefCell<PathBuf>,
        requests: RefCell<Vec<String>>,
        /// Настройки вида, которые просили поменять.
        views: RefCell<Vec<String>>,
    }

    impl Runner for Fake {
        fn run(&self, script: &Path) -> Result<(), BridgeError> {
            let folder = script.parent().unwrap();
            let request = fs::read_to_string(folder.join("request.txt")).unwrap();
            let field = |name: &str| {
                let mut lines = request.lines().filter_map(|line| line.split_once('='));
                let found = lines.find(|(key, _)| *key == name);
                found.map(|(_, value)| value.to_owned()).unwrap_or_default()
            };
            let command = field("command");
            if command == "open" {
                *self.seen.theme.borrow_mut() = field("theme").into();
            }
            if command == "view" {
                self.seen.views.borrow_mut().push(field("view"));
            }
            self.seen.requests.borrow_mut().push(command);
            let answer = format!(
                "status=ok\nversion=7.84\nresources={}\ntheme={}\nundo={}\nend=1\n",
                self.resources.display(),
                self.seen.theme.borrow().display(),
                self.undo
            );
            fs::write(folder.join(format!("result-{}.txt", field("id"))), answer).unwrap();
            Ok(())
        }
    }

    fn reaper(folder: &Path, theme: &str) -> Bridge<Fake> {
        reaper_with(folder, theme, "").0
    }

    /// REAPER и то, что до него дойдёт.
    fn reaper_with(folder: &Path, theme: &str, undo: &'static str) -> (Bridge<Fake>, Rc<Seen>) {
        let seen = Rc::new(Seen::default());
        *seen.theme.borrow_mut() = theme.into();
        let fake = Fake {
            resources: folder.join("REAPER"),
            undo,
            seen: seen.clone(),
        };
        let bridge = Bridge::new(fake, &folder.join("обмен"), Duration::from_millis(200));
        (bridge.unwrap(), seen)
    }

    fn grid_order(value: &str) -> Step {
        Step::Variable {
            name: "gridinbg".to_owned(),
            value: value.to_owned(),
        }
    }

    const LABELS_ABOVE: Step = Step::Toggle {
        action: 40258,
        on: true,
    };

    #[test]
    fn the_view_of_reaper_follows_the_theme() {
        let folder = tempfile::tempdir().unwrap();
        let (bridge, seen) = reaper_with(folder.path(), "", "v:gridinbg:1");
        let mut project = Project::starter();
        project.reaper.insert(View::GridOrder, "under".to_owned());
        let applied = apply_through(&bridge, &project).unwrap();
        assert_eq!(*seen.views.borrow(), ["v:gridinbg:2"]);
        assert_eq!(*seen.requests.borrow(), ["info", "open", "view"]);
        assert_eq!(applied.view, [grid_order("1")]);
    }

    #[test]
    fn a_theme_without_choices_leaves_the_settings_of_reaper_alone() {
        let folder = tempfile::tempdir().unwrap();
        let (bridge, seen) = reaper_with(folder.path(), "", "");
        let applied = apply_through(&bridge, &Project::starter()).unwrap();
        assert_eq!(*seen.requests.borrow(), ["info", "open"]);
        assert_eq!(applied.view, []);
    }

    #[test]
    fn restoring_returns_the_theme_and_the_settings() {
        let folder = tempfile::tempdir().unwrap();
        let (bridge, seen) = reaper_with(folder.path(), "C:/темы/Новая.ReaperTheme", "");
        let before = Before {
            theme: Some("C:/темы/Прежняя.ReaperTheme".into()),
            view: vec![grid_order("1")],
        };
        restore_through(&bridge, &before).unwrap();
        assert_eq!(*seen.requests.borrow(), ["open", "view"]);
        assert_eq!(*seen.views.borrow(), ["v:gridinbg:1"]);
        let theme = seen.theme.borrow().clone();
        assert_eq!(theme, Path::new("C:/темы/Прежняя.ReaperTheme"));

        // Тема та же, менялись только настройки: тему REAPER не перечитывает.
        let only_view = Before {
            theme: None,
            view: vec![LABELS_ABOVE],
        };
        restore_through(&bridge, &only_view).unwrap();
        assert_eq!(seen.requests.borrow()[2..], ["view"]);
    }

    /// Второе применение меняет уже изменённое: возвращаться надо к тому, что
    /// было до первого.
    #[test]
    fn the_first_state_of_reaper_is_the_one_remembered() {
        let mut before = Before::default();
        assert!(before.is_empty());
        before.remember(Applied {
            previous: Some("Прежняя".into()),
            view: vec![grid_order("1")],
        });
        before.remember(Applied {
            previous: None,
            view: vec![grid_order("2"), LABELS_ABOVE],
        });
        assert_eq!(before.theme.as_deref(), Some(Path::new("Прежняя")));
        assert_eq!(before.view, [grid_order("1"), LABELS_ABOVE]);
        assert!(!before.is_empty());
    }

    #[test]
    fn installs_the_theme_and_remembers_the_previous_one() {
        let folder = tempfile::tempdir().unwrap();
        let bridge = reaper(folder.path(), "C:/темы/Прежняя.ReaperTheme");
        let applied = apply_through(&bridge, &Project::starter()).unwrap();
        assert_eq!(
            applied.previous.as_deref(),
            Some(Path::new("C:/темы/Прежняя.ReaperTheme"))
        );
        let themes = folder.path().join("REAPER").join("ColorThemes");
        let pictures = themes.join(theme_io::image_folder("Новая тема"));
        let layout = fs::read_to_string(pictures.join("rtconfig.txt")).unwrap();
        assert!(pictures.join("200").join("track_mute_on.png").exists());
        assert!(layout.contains("set tcp.size"));
        assert!(themes.join("Новая тема.ReaperTheme").exists());

        // Повторное применение не должно забыть, к чему возвращаться.
        let again = apply_through(&bridge, &Project::starter()).unwrap();
        assert_eq!(again.previous, None);
    }

    #[test]
    fn a_broken_project_does_not_reach_reaper() {
        let folder = tempfile::tempdir().unwrap();
        let bridge = reaper(folder.path(), "");
        let mut project = Project::starter();
        project.fonts.clear();
        let error = apply_through(&bridge, &project).unwrap_err();
        assert!(matches!(error, ApplyError::Build(_)));
        assert!(error.to_string().contains("шрифта"), "{error}");
        assert!(!folder.path().join("REAPER").exists());
    }

    #[test]
    fn export_writes_one_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("Ночь.ReaperThemeZip");
        let mut project = Project::starter();
        export(&project, &path).unwrap();
        let content = fs::read(&path).unwrap();
        assert!(content.starts_with(b"PK"));
        project.fonts.clear();
        let error = export(&project, &path).unwrap_err();
        assert!(matches!(error, ApplyError::Build(_)));
        assert_eq!(fs::read(&path).unwrap(), content, "прежний файл цел");
    }

    #[test]
    fn a_foreign_theme_is_not_overwritten() {
        let folder = tempfile::tempdir().unwrap();
        let themes = folder.path().join("REAPER").join("ColorThemes");
        fs::create_dir_all(&themes).unwrap();
        fs::write(themes.join("Новая тема.ReaperTheme"), "чужая").unwrap();
        let bridge = reaper(folder.path(), "");
        let error = apply_through(&bridge, &Project::starter()).unwrap_err();
        assert!(matches!(
            error,
            ApplyError::Install(InstallError::NameTaken(_))
        ));
    }
}
