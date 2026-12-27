//! Страницы проекта, которые едут вместе с программой.

use crate::Outcome;

const CREDITS: &str = "## License and credits";
/// Начало адреса ссылки в Markdown.
const TARGET: &str = "](";
/// Ветка, на которую ведут ссылки.
const BRANCH: &str = "main";
const PICTURES: [&str; 2] = [".gif", ".png"];

/// Чей код вошёл в саму программу: последний раздел первой страницы.
pub fn credits(page: &str) -> Outcome<String> {
    let (_, credits) = page
        .split_once(CREDITS)
        .ok_or_else(|| format!("в README нет раздела «{CREDITS}»"))?;
    Ok(credits.trim_start().to_owned())
}

/// Страница из папки `folder` без самого репозитория рядом: её ссылки ведут в него.
pub fn online(page: &str, repository: &str, folder: &str) -> String {
    let mut parts = page.split(TARGET);
    let mut online = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        online.push_str(TARGET);
        let target = part.split(')').next().unwrap_or_default();
        if !target.starts_with('#') && !target.contains("://") {
            let is_picture = PICTURES.iter().any(|kind| target.ends_with(kind));
            let view = if is_picture { "raw" } else { "blob" };
            online.push_str(&format!("{repository}/{view}/{BRANCH}/{folder}/"));
        }
        online.push_str(part);
    }
    online
}
