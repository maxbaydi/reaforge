//! Готовая тема: применение в открытом REAPER и один файл для других.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bridge::{Bridge, BridgeError, InstallError, ReaperProcess, Runner, archive, install};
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

/// Возвращает тему, которая была включена до [`apply`].
pub fn restore(theme: &Path) -> Result<(), ApplyError> {
    connect()?.open_theme(theme)?;
    Ok(())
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
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;

    use super::*;

    /// Вместо REAPER: запоминает включённую тему и отвечает на запросы.
    struct Fake {
        resources: PathBuf,
        theme: RefCell<PathBuf>,
        requests: RefCell<Vec<String>>,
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
                *self.theme.borrow_mut() = field("theme").into();
            }
            self.requests.borrow_mut().push(command);
            let answer = format!(
                "status=ok\nversion=7.84\nresources={}\ntheme={}\nend=1\n",
                self.resources.display(),
                self.theme.borrow().display()
            );
            fs::write(folder.join(format!("result-{}.txt", field("id"))), answer).unwrap();
            Ok(())
        }
    }

    fn reaper(folder: &Path, theme: &str) -> Bridge<Fake> {
        let fake = Fake {
            resources: folder.join("REAPER"),
            theme: RefCell::new(theme.into()),
            requests: RefCell::default(),
        };
        Bridge::new(fake, &folder.join("обмен"), Duration::from_millis(200)).unwrap()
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
