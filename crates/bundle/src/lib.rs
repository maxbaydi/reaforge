//! Готовая тема целиком: раскладка, цвета и картинки.

use std::collections::BTreeMap;

use art::{ArtError, Plan};
use bridge::ThemeFiles;
use compiler::Compiler;
use project::{Credit, Problem, Project};

const LAYOUT_FILE: &str = "rtconfig.txt";
/// Авторы и лицензии чужих рисунков: их нужно называть вместе с темой.
const CREDITS_FILE: &str = "credits.txt";

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("в проекте есть ошибки: {}", list(.0))]
    Project(Vec<Problem>),
    #[error(transparent)]
    Art(#[from] ArtError),
}

fn list(problems: &[Problem]) -> String {
    let texts: Vec<String> = problems.iter().map(ToString::to_string).collect();
    texts.join("; ")
}

/// Собирает все файлы темы. Рисует картинки в трёх масштабах, поэтому занимает
/// доли секунды: из окна вызывается в отдельном потоке.
pub fn theme(project: &Project) -> Result<ThemeFiles, BuildError> {
    let theme = Compiler::new(project).map_err(BuildError::Project)?.theme();
    let mut files = ThemeFiles::new(&project.name, theme.colors);
    files.add(LAYOUT_FILE, theme.layout);
    for (path, picture) in Plan::new(project).files()? {
        files.add(path, picture);
    }
    if !project.art.credits.is_empty() {
        files.add(CREDITS_FILE, credits(&project.art.credits));
    }
    Ok(files)
}

fn credits(credits: &BTreeMap<String, Credit>) -> String {
    let lines = credits.values().map(|credit| {
        let parts = [&credit.title, &credit.author, &credit.license, &credit.link];
        let known: Vec<&str> = parts
            .into_iter()
            .map(String::as_str)
            .filter(|part| !part.is_empty())
            .collect();
        format!("{}\n", known.join(" — "))
    });
    lines.collect()
}
