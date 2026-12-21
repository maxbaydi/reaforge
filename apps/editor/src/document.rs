//! Открытый проект: файл, история правок и копия на случай сбоя.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use catalog::Panel;
use project::{Design, History, LoadError, Project};

use crate::settings;

/// Расширение файла проекта.
pub const EXTENSION: &str = "reaforge.json";
const RECOVERY_FOLDER: &str = "recovery";
/// Имя копии проекта, которого ещё нет на диске.
const UNSAVED: &str = "new";

#[derive(Clone, Debug)]
pub struct Document {
    history: History,
    path: Option<PathBuf>,
}

impl Document {
    pub fn new(project: Project, path: Option<PathBuf>) -> Self {
        Self {
            history: History::new(project),
            path,
        }
    }

    pub fn open(path: &Path) -> Result<Self, LoadError> {
        Ok(Self::new(Project::load(path)?, Some(path.to_path_buf())))
    }

    /// Новая тема на основе готовой: файла у неё ещё нет.
    pub fn based_on(mut project: Project) -> Self {
        project.name = next_name(&project.name);
        Self::new(project, None)
    }

    pub fn project(&self) -> &Project {
        self.history.project()
    }

    /// Оформление панели. У панели, которой нет в проекте, оно пустое.
    pub fn design(&self, panel: Panel) -> Design {
        let design = self.project().panels.get(&panel);
        design.cloned().unwrap_or_default()
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Правка проекта. Подряд идущие правки с одним названием — один шаг отмены.
    pub fn edit(&mut self, action: &str, change: impl FnOnce(&mut Project)) {
        self.history.edit(action, change);
    }

    /// Правка, которая сразу становится отдельным шагом отмены.
    pub fn apply(&mut self, change: impl FnOnce(&mut Project)) {
        self.history.finish();
        self.history.edit("", change);
        self.history.finish();
    }

    pub fn finish(&mut self) {
        self.history.finish();
    }

    pub fn undo(&mut self) {
        self.history.undo();
    }

    pub fn redo(&mut self) {
        self.history.redo();
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn is_modified(&self) -> bool {
        self.history.is_modified()
    }

    /// Сохраняет проект; копия на случай сбоя после этого не нужна.
    pub fn save(&mut self, path: PathBuf) -> io::Result<()> {
        self.history.finish();
        self.project().save(&path)?;
        self.history.mark_saved();
        Recovery::for_project(self.path()).clear();
        self.path = Some(path);
        Ok(())
    }

    /// Имя файла, которое программа предложит для этой темы.
    pub fn suggested_name(&self, extension: &str) -> String {
        let forbidden = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
        let name = self.project().name.replace(forbidden, "");
        format!("{}.{extension}", name.trim())
    }
}

/// Имя следующей темы серии: «Ночь» → «Ночь 2» → «Ночь 3».
fn next_name(name: &str) -> String {
    let (stem, number) = match name.rsplit_once(' ') {
        Some((stem, number)) => (stem, number.parse::<u32>().ok()),
        None => (name, None),
    };
    match number {
        Some(number) => format!("{stem} {}", number.saturating_add(1)),
        None => format!("{name} 2"),
    }
}

/// Копия несохранённых правок. Она остаётся после сбоя или закрытия окна и
/// предлагается, когда тот же проект откроют снова.
#[derive(Clone, Debug, PartialEq)]
pub struct Recovery {
    file: PathBuf,
}

impl Recovery {
    pub fn for_project(path: Option<&Path>) -> Self {
        Self::inside(&settings::folder().join(RECOVERY_FOLDER), path)
    }

    fn inside(folder: &Path, path: Option<&Path>) -> Self {
        // Полный путь нельзя сделать именем файла, поэтому берётся его код.
        let name = match path {
            Some(path) => theme_io::image_folder(&format!("…{}", path.display())),
            None => UNSAVED.into(),
        };
        let file = folder.join(format!("{name}.{EXTENSION}"));
        Self { file }
    }

    pub fn write(&self, project: &Project) -> io::Result<()> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        project.save(&self.file)
    }

    /// Проект из копии. Повреждённая копия ничем не поможет и не мешает.
    pub fn read(&self) -> Option<Project> {
        Project::load(&self.file).ok()
    }

    pub fn clear(&self) {
        let _ = fs::remove_file(&self.file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_remembers_the_file_and_the_state() {
        let folder = tempfile::tempdir().unwrap();
        let mut document = Document::new(Project::starter(), None);
        assert_eq!(
            document.suggested_name(EXTENSION),
            "Новая тема.reaforge.json"
        );
        document.apply(|project| project.name = "Ночь: 2/3".into());
        assert_eq!(document.suggested_name(EXTENSION), "Ночь 23.reaforge.json");
        assert!(document.is_modified() && document.can_undo());
        let path = folder.path().join("Ночь.reaforge.json");
        document.save(path.clone()).unwrap();
        assert!(!document.is_modified());
        assert_eq!(document.path(), Some(path.as_path()));
        assert_eq!(Document::open(&path).unwrap().project().name, "Ночь: 2/3");
        document.undo();
        assert!(document.is_modified(), "в файле осталось новое имя");
    }

    #[test]
    fn next_theme_of_a_series_starts_from_a_ready_one() {
        let folder = tempfile::tempdir().unwrap();
        let mut first = Document::new(Project::starter(), None);
        first.apply(|project| project.name = "Ночь".into());
        first
            .save(folder.path().join("Ночь.reaforge.json"))
            .unwrap();
        let second = Document::based_on(first.project().clone());
        assert_eq!(second.project().name, "Ночь 2");
        assert_eq!(second.project().panels, first.project().panels);
        assert!(second.path().is_none() && !second.can_undo());
        let third = Document::based_on(second.project().clone());
        assert_eq!(third.project().name, "Ночь 3");
    }

    #[test]
    fn failed_save_keeps_the_changes() {
        let folder = tempfile::tempdir().unwrap();
        let mut document = Document::new(Project::starter(), None);
        document.apply(|project| project.name = "Другая".into());
        let missing = folder.path().join("нет такой папки").join("а.json");
        assert!(document.save(missing).is_err());
        assert!(document.is_modified() && document.path().is_none());
    }

    #[test]
    fn every_project_has_its_own_recovery_copy() {
        let folder = tempfile::tempdir().unwrap();
        let copy = |path: Option<&str>| Recovery::inside(folder.path(), path.map(Path::new));
        let (first, second) = (copy(Some("C:/темы/а.json")), copy(Some("C:/темы/б.json")));
        assert!(first != second && first != copy(None));
        assert_eq!(first.read(), None);
        let mut project = Project::starter();
        project.name = "Черновик".into();
        first.write(&project).unwrap();
        assert_eq!(first.read().unwrap().name, "Черновик");
        assert_eq!(second.read(), None);
        first.clear();
        assert_eq!(first.read(), None);
        fs::write(&second.file, "{").unwrap();
        assert_eq!(second.read(), None, "повреждённая копия");
    }
}
