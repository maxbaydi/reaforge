//! Верхняя строка: файл, отмена, имя темы и применение в REAPER.

use dioxus::prelude::*;

use crate::apply::{self, ApplyError, Before};
use crate::editor::{Notice, editor};
use crate::files;
use crate::icon::{self, IconButton};
use crate::input::Input;
use crate::messages;
use crate::text::{LANGUAGE, Language, t};

/// Руководство на страницах проекта.
const GUIDE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/docs/tutorial.md");
const RUSSIAN_GUIDE: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/main/docs/tutorial.ru.md"
);

#[component]
pub fn Top(ready: bool) -> Element {
    let editor = editor();
    let document = editor.document.read();
    rsx! {
        header { class: "top",
            span { class: "brand", "ReaForge" }
            nav { class: "files", "aria-label": t("Файл", "File"),
                button { title: "Ctrl+N", onclick: move |_| files::new(editor), {t("Новый", "New")} }
                button { title: "Ctrl+O", onclick: move |_| files::open(editor),
                    {t("Открыть", "Open")}
                }
                button {
                    title: "Ctrl+S",
                    // Точка на кнопке — есть несохранённые правки.
                    "data-modified": "{document.is_modified()}",
                    onclick: move |_| files::save(editor),
                    {t("Сохранить", "Save")}
                }
                button { title: "Ctrl+Shift+S", onclick: move |_| files::save_as(editor),
                    {t("Сохранить как…", "Save as…")}
                }
            }
            div { class: "history",
                IconButton {
                    name: t("Отменить", "Undo"),
                    drawing: icon::UNDO,
                    disabled: !document.can_undo(),
                    onclick: move |()| editor.undo(),
                }
                IconButton {
                    name: t("Повторить", "Redo"),
                    drawing: icon::UNDO,
                    mirrored: true,
                    disabled: !document.can_redo(),
                    onclick: move |()| editor.redo(),
                }
            }
            Input {
                class: "title",
                name: t("Имя темы", "Theme name"),
                value: document.project().name.clone(),
                oninput: move |name| editor.rename(name),
                onchange: move |_| editor.finish(),
            }
            ApplyBar { ready }
            // Ссылку открывает браузер системы: окно программы остаётся на месте.
            a {
                class: "help",
                href: t(RUSSIAN_GUIDE, GUIDE),
                title: t("Руководство с видео", "Guide with videos"),
                "aria-label": t("Руководство с видео", "Guide with videos"),
                "?"
            }
            button {
                class: "language",
                title: LANGUAGE().choose("Switch to English", "Переключить на русский"),
                onclick: move |_| Language::switch(),
                {LANGUAGE().choose("EN", "RU")}
            }
        }
    }
}

/// Применение темы в REAPER и возврат к прежней.
#[component]
fn ApplyBar(ready: bool) -> Element {
    let editor = editor();
    let mut notice = editor.notice;
    let mut working = use_signal(|| false);
    let mut before = use_signal(Before::default);
    let mut start = move |message: &str| {
        working.set(true);
        notice.set(Some(Notice::Info(message.into())));
    };
    let sending = t("Передаю в REAPER…", "Sending to REAPER…");
    let mut finish = move |result: Result<&str, String>| {
        working.set(false);
        notice.set(Some(match result {
            Ok(message) => Notice::Info(message.into()),
            Err(message) => Notice::Failure(message),
        }));
    };

    let apply = move |_| async move {
        start(sending);
        let project = editor.document.peek().project().clone();
        let result = in_background({
            let project = project.clone();
            move || apply::apply(&project)
        });
        let result = result.await.map(|applied| {
            let has_new_view = !applied.view.is_empty();
            before.write().remember(applied);
            if has_new_view {
                t(
                    "Тема включена в REAPER, его настройки вида изменены",
                    "The theme is on in REAPER, its view settings are changed",
                )
            } else {
                t("Тема включена в REAPER", "The theme is on in REAPER")
            }
        });
        finish(result.map_err(|error| error.text(&project)));
    };
    let export = move |_| async move {
        let Some(path) = files::ask_archive(editor).await else {
            return;
        };
        start(t("Собираю файл темы…", "Building the theme file…"));
        let project = editor.document.peek().project().clone();
        let result = in_background({
            let project = project.clone();
            move || apply::export(&project, &path)
        });
        let result = result.await;
        let result = result.map(|()| t("Файл темы готов", "The theme file is ready"));
        finish(result.map_err(|error| error.text(&project)));
    };
    let restore = move |_| async move {
        let known = before();
        start(sending);
        let result = in_background(move || apply::restore(&known)).await;
        if result.is_ok() {
            before.set(Before::default());
        }
        let project = editor.document.peek().project().clone();
        let result = result.map(|()| {
            t(
                "REAPER возвращён к прежнему виду",
                "REAPER is back to its previous look",
            )
        });
        finish(result.map_err(|error| error.text(&project)));
    };

    rsx! {
        div { class: "apply",
            match notice() {
                None => rsx! {},
                Some(Notice::Info(message)) => rsx! {
                    output { title: "{message}", "{message}" }
                },
                Some(Notice::Failure(message)) => rsx! {
                    output { class: "failed", role: "alert", title: "{message}", "{message}" }
                },
            }
            if !before.read().is_empty() {
                button { disabled: working(), onclick: restore,
                    match before.read().theme.as_deref().and_then(|theme| theme.file_stem()) {
                        Some(name) => rsx! {
                            {t("Вернуть", "Restore")}
                            " «{name.display()}»"
                        },
                        None => rsx! {
                            {t("Вернуть настройки REAPER", "Restore REAPER settings")}
                        },
                    }
                }
            }
            button {
                title: t("Тема одним файлом .ReaperThemeZip", "The theme as one .ReaperThemeZip file"),
                disabled: working() || !ready,
                onclick: export,
                {t("Экспорт…", "Export…")}
            }
            button { class: "primary", disabled: working() || !ready, onclick: apply,
                {t("Применить в REAPER", "Apply in REAPER")}
            }
        }
    }
}

enum Failure {
    Apply(ApplyError),
    /// Работа оборвалась: ошибка самой программы.
    Broken(tokio::task::JoinError),
}

impl Failure {
    fn text(&self, project: &project::Project) -> String {
        match self {
            Self::Apply(error) => messages::apply(project, error),
            Self::Broken(error) => format!("{}: {error}", t("Внутренняя ошибка", "Internal error")),
        }
    }
}

/// Выполняет долгую работу вне потока окна: REAPER отвечает не сразу.
async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ApplyError> + Send + 'static,
) -> Result<T, Failure> {
    let result = tokio::task::spawn_blocking(work).await;
    result.map_err(Failure::Broken)?.map_err(Failure::Apply)
}
