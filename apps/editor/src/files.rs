//! Файлы проекта: открыть, сохранить, вернуть несохранённое.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bridge::ARCHIVE_EXTENSION;
use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{use_wry_event_handler, window};
use dioxus::prelude::*;
use project::{File, FontFile, LoadError, Project};
use rfd::AsyncFileDialog;

use crate::document::{Document, EXTENSION, Recovery};
use crate::donors::Donors;
use crate::editor::{Editor, Notice, editor};
use crate::messages;
use crate::settings;
use crate::snapshot::Fitting;
use crate::sources::Sources;
use crate::starter;
use crate::text::t;

const KIND: &str = "ReaForge";
/// Копия пишется, когда правки затихают: во время перетаскивания они идут
/// десятками в секунду.
const QUIET: Duration = Duration::from_millis(800);

/// Вопрос, без ответа на который продолжить нельзя.
#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    /// Остались правки, которые не успели сохранить.
    Recovered(Box<Project>),
    /// Проект изменён, а его собираются закрыть.
    Unsaved(Next),
    /// С чего начать новую тему.
    Start,
    /// Какие цвета взять со снимка.
    Snapshot,
    /// Из какой темы REAPER взять рисунки этих картинок.
    Donor(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    New,
    Open,
}

/// Проект, с которого начинается работа: из командной строки, последний или
/// шаблон. Ошибка — если файл открыть не удалось.
pub fn first() -> (Document, Option<LoadError>) {
    let given = std::env::args_os().nth(1).map(PathBuf::from);
    let path = given.or_else(|| {
        let last = settings::load().last_project;
        last.filter(|path| path.exists())
    });
    match path.map(|path| Document::open(&path)) {
        Some(Ok(document)) => (document, None),
        Some(Err(error)) => (starter(), Some(error)),
        None => (starter(), None),
    }
}

fn starter() -> Document {
    Document::new(starter::starter(), None)
}

/// Следит за окном: хранит копию правок и пишет имя проекта в заголовке.
pub fn use_files(editor: Editor) {
    let document = editor.document;
    use_hook(|| offer_recovery(editor));
    // Каждая правка отменяет прошлое ожидание и начинает новое.
    let _copying = use_resource(move || {
        let _ = document.read();
        async move {
            tokio::time::sleep(QUIET).await;
            keep_copy(editor);
        }
    });
    use_wry_event_handler(move |event, _| {
        let is_closing = matches!(
            event,
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            }
        );
        if is_closing {
            keep_copy(editor);
        }
    });
    let title = use_memo(move || {
        let document = document.read();
        let mark = if document.is_modified() { "● " } else { "" };
        let file = document.path().and_then(Path::file_name);
        let name = match file {
            Some(file) => file.display().to_string(),
            None => t("Без файла", "Not saved yet").to_owned(),
        };
        format!("{mark}{name} — ReaForge")
    });
    use_effect(move || window().set_title(&title.read()));
}

/// Записывает копию несохранённых правок. Когда их нет, копия не нужна.
fn keep_copy(mut editor: Editor) {
    // Пока пользователь не ответил, прошлая копия — единственная.
    if matches!(*editor.question.peek(), Some(Question::Recovered(_))) {
        return;
    }
    let document = editor.document.peek();
    let recovery = Recovery::for_project(document.path());
    if !document.is_modified() {
        recovery.clear();
        return;
    }
    if let Err(error) = recovery.write(document.project()) {
        let message = t(
            "Не удалось сохранить копию правок",
            "Could not keep a copy of the changes",
        );
        let notice = Notice::Failure(format!("{message}: {error}"));
        editor.notice.set(Some(notice));
    }
}

/// Спрашивает о правках, которые остались с прошлого раза.
fn offer_recovery(mut editor: Editor) {
    let document = editor.document.peek();
    let kept = Recovery::for_project(document.path()).read();
    if let Some(kept) = kept.filter(|kept| kept != document.project()) {
        editor
            .question
            .set(Some(Question::Recovered(Box::new(kept))));
    }
}

/// Показывает другой проект вместо нынешнего.
pub fn switch(mut editor: Editor, document: Document) {
    let path = document.path().map(Path::to_path_buf);
    settings::change(|settings| settings.last_project = path);
    editor.notice.set(None);
    editor.replace(document);
    offer_recovery(editor);
}

pub fn new(editor: Editor) {
    leave(editor, Next::New);
}

pub fn open(editor: Editor) {
    leave(editor, Next::Open);
}

fn leave(mut editor: Editor, next: Next) {
    if editor.document.peek().is_modified() {
        editor.question.set(Some(Question::Unsaved(next)));
    } else {
        go(editor, next);
    }
}

fn go(mut editor: Editor, next: Next) {
    match next {
        Next::New => editor.question.set(Some(Question::Start)),
        Next::Open => {
            spawn(async move {
                if let Some(document) = pick(editor).await {
                    switch(editor, document);
                }
            });
        }
    }
}

/// Проект из выбранного файла. Ошибка открытия видна в верхней строке.
pub async fn pick(mut editor: Editor) -> Option<Document> {
    let file = dialog().pick_file().await?;
    match Document::open(file.path()) {
        Ok(document) => Some(document),
        Err(error) => {
            let notice = Notice::Failure(messages::load(&error));
            editor.notice.set(Some(notice));
            None
        }
    }
}

/// Виды рисунков, которые понимает редактор.
pub const PICTURES: [&str; 2] = ["svg", "png"];

fn picture_dialog() -> AsyncFileDialog {
    AsyncFileDialog::new()
        .add_filter("SVG, PNG", &PICTURES)
        .set_parent(&*window().window)
}

/// Спрашивает рисунок. Нечитаемый в проект не попадает. Знак закрашивается
/// одним цветом, поэтому для него нужен рисунок с прозрачным фоном.
pub async fn pick_picture(mut editor: Editor, is_sign: bool) -> Option<(String, File)> {
    let picked = picture_dialog().pick_file().await?;
    match read_picture(picked.path(), is_sign) {
        Ok(picture) => Some(picture),
        Err(message) => {
            editor.notice.set(Some(Notice::Failure(message)));
            None
        }
    }
}

/// Спрашивает сразу несколько рисунков.
pub async fn pick_pictures() -> Vec<PathBuf> {
    let picked = picture_dialog().pick_files().await.unwrap_or_default();
    picked.iter().map(|file| file.path().to_owned()).collect()
}

/// Виды файлов шрифта.
const FONTS: [&str; 2] = ["ttf", "otf"];
/// Так начинается файл шрифта вида OTF.
const OTF_MARK: &[u8] = b"OTTO";

/// Спрашивает файл шрифта и возвращает его название и содержимое. Файл, который
/// шрифтом не оказался, в проект не попадает.
pub async fn pick_font(mut editor: Editor) -> Option<(String, Option<FontFile>)> {
    let dialog = AsyncFileDialog::new()
        .add_filter(t("Шрифты", "Fonts"), &FONTS)
        .set_parent(&*window().window);
    let picked = dialog.pick_file().await?;
    let bytes = std::fs::read(picked.path()).map_err(|error| error.to_string());
    let font = bytes.and_then(|bytes| {
        let face = art::face_name(&bytes);
        let face = face.ok_or_else(|| t("это не шрифт", "this is not a font").to_owned())?;
        Ok((face, Some(FontFile::new(bytes))))
    });
    match font {
        Ok(font) => Some(font),
        Err(reason) => {
            let message = t("Шрифт не читается", "The font cannot be read");
            let name = file_name(picked.path());
            let notice = Notice::Failure(format!("{message} «{name}»: {reason}"));
            editor.notice.set(Some(notice));
            None
        }
    }
}

/// Открывает шрифт из проекта в системном окне, где его можно установить.
pub fn install_font(face: &str, file: &FontFile) -> std::io::Result<()> {
    let is_otf = file.bytes().starts_with(OTF_MARK);
    let extension = if is_otf { FONTS[1] } else { FONTS[0] };
    let folder = std::env::temp_dir().join("reaforge-fonts");
    std::fs::create_dir_all(&folder)?;
    let path = folder.join(format!("{face}.{extension}"));
    std::fs::write(&path, file.bytes())?;
    // Системная программа просмотра: в ней есть кнопка «Установить».
    let viewer = if cfg!(windows) { "explorer" } else { "open" };
    std::process::Command::new(viewer)
        .arg(path)
        .spawn()
        .map(drop)
}

/// Окончание имени файла строчными буквами.
pub fn extension(path: &Path) -> String {
    let extension = path.extension().unwrap_or_default();
    extension.to_string_lossy().to_lowercase()
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// Имя и содержимое рисунка. Ошибка — готовое сообщение.
pub fn read_picture(path: &Path, is_sign: bool) -> Result<(String, File), String> {
    let name = file_name(path);
    let bytes = std::fs::read(path).map_err(|error| error.to_string());
    let file = bytes.map(File::new);
    let file = file.and_then(|file| art::check(&file).map(|()| file));
    let file = file.map_err(|reason| {
        let message = t("Рисунок не читается", "The picture cannot be read");
        format!("{message} «{name}»: {reason}")
    })?;
    if is_sign && art::is_solid(&file) {
        let message = t(
            "у рисунка непрозрачный фон, вместо иконки получился бы квадрат. Возьмите SVG или PNG с прозрачным фоном",
            "the picture has a solid background, the icon would be a square. Use an SVG or a transparent PNG",
        );
        return Err(format!("«{name}»: {message}"));
    }
    Ok((name, file))
}

fn dialog() -> AsyncFileDialog {
    AsyncFileDialog::new()
        .add_filter(KIND, &[EXTENSION])
        .set_parent(&*window().window)
}

/// Куда записать новый файл. Предлагает имя темы и папку проекта.
async fn ask_place(editor: Editor, dialog: AsyncFileDialog, extension: &str) -> Option<PathBuf> {
    let mut dialog = dialog.set_file_name(editor.document.peek().suggested_name(extension));
    if let Some(folder) = editor.document.peek().path().and_then(Path::parent) {
        dialog = dialog.set_directory(folder);
    }
    let file = dialog.save_file().await?;
    Some(file.path().to_path_buf())
}

/// Куда сохранить тему, собранную в один файл.
pub async fn ask_archive(editor: Editor) -> Option<PathBuf> {
    let dialog = AsyncFileDialog::new()
        .add_filter("REAPER", &[ARCHIVE_EXTENSION])
        .set_parent(&*window().window);
    ask_place(editor, dialog, ARCHIVE_EXTENSION).await
}

/// Сохраняет проект. Без файла спрашивает, куда.
pub fn save(editor: Editor) {
    spawn(async move {
        store(editor, false).await;
    });
}

pub fn save_as(editor: Editor) {
    spawn(async move {
        store(editor, true).await;
    });
}

/// Возвращает `false`, если проект остался несохранённым.
async fn store(mut editor: Editor, asks: bool) -> bool {
    let known = editor.document.peek().path().map(Path::to_path_buf);
    let path = match known.filter(|_| !asks) {
        Some(path) => path,
        None => match ask_place(editor, dialog(), EXTENSION).await {
            Some(path) => path,
            None => return false,
        },
    };
    let result = editor.document.write().save(path.clone());
    let notice = match &result {
        Ok(()) => Notice::Info(t("Сохранено", "Saved").into()),
        Err(error) => {
            let message = t("Не удалось сохранить", "Could not save");
            Notice::Failure(format!("{message} {}: {error}", path.display()))
        }
    };
    editor.notice.set(Some(notice));
    if result.is_ok() {
        settings::change(|settings| settings.last_project = Some(path));
    }
    result.is_ok()
}

/// Esc закрывает вопрос так же, как «Отмена». Судьбу несохранённых правок он не
/// решает: их либо возвращают, либо удаляют.
pub fn dismiss(mut editor: Editor) {
    let is_recovered = matches!(*editor.question.peek(), Some(Question::Recovered(_)));
    if !is_recovered {
        editor.question.set(None);
    }
}

/// Окно с вопросом поверх редактора.
#[component]
pub fn Questions() -> Element {
    let editor = editor();
    let mut question = editor.question;
    let Some(current) = question() else {
        return rsx! {};
    };
    let (title, text) = match &current {
        Question::Recovered(_) => (
            t("Остались несохранённые правки", "There are unsaved changes"),
            t(
                "Программа закрылась раньше, чем проект был сохранён. Вернуть правки?",
                "The program closed before the project was saved. Restore the changes?",
            ),
        ),
        Question::Unsaved(_) => (
            t("Сохранить изменения?", "Save the changes?"),
            t(
                "В проекте есть правки, которых нет в файле.",
                "The project has changes that are not in the file.",
            ),
        ),
        Question::Start => (
            t("Новая тема", "New theme"),
            t(
                "С чего начать? Готовая тема даст новой свои панели, палитру и виды.",
                "Where to start? A ready theme gives the new one its panels, palette and looks.",
            ),
        ),
        Question::Donor(_) => (
            t("Взять из темы REAPER", "Take from a REAPER theme"),
            t(
                "Так это нарисовано в темах, установленных в REAPER. Щёлкните тему — и рисунок станет вашим.",
                "This is how it is drawn in the themes installed in REAPER. Click a theme to make the picture yours.",
            ),
        ),
        Question::Snapshot => (
            t("Цвета со снимка", "Colors from a screenshot"),
            match editor.snapshot.read().is_some() {
                true => t(
                    "Цвета подобраны сами. Неточный выберите справа и щёлкните нужное место на снимке.",
                    "The colors are picked for you. Select a wrong one on the right and click the right spot on the screenshot.",
                ),
                false => t(
                    "Сделайте снимок программы, на которую должна быть похожа тема, и вставьте его: Ctrl+V. Подойдёт и файл.",
                    "Take a screenshot of the program your theme should look like and paste it with Ctrl+V, or choose a file.",
                ),
            },
        ),
    };
    let is_wide = match current {
        Question::Snapshot => editor.snapshot.read().is_some(),
        Question::Donor(_) => true,
        _ => false,
    };
    rsx! {
        div { class: "shade",
            div {
                class: if is_wide { "dialog wide" } else { "dialog" },
                role: "alertdialog",
                "aria-modal": "true",
                "aria-label": title,
                h1 { {title} }
                p { {text} }
                match current {
                    Question::Recovered(kept) => rsx! {
                        div { class: "answers",
                            button {
                                onclick: move |_| {
                                    question.set(None);
                                    Recovery::for_project(editor.document.peek().path()).clear();
                                },
                                {t("Удалить правки", "Discard")}
                            }
                            button {
                                class: "primary",
                                onmounted: focus,
                                onclick: move |_| {
                                    question.set(None);
                                    let kept = kept.clone();
                                    editor.change(|project| *project = *kept);
                                    editor.restart();
                                },
                                {t("Вернуть", "Restore")}
                            }
                        }
                    },
                    Question::Start => rsx! {
                        Sources {}
                    },
                    Question::Snapshot => rsx! {
                        Fitting {}
                    },
                    Question::Donor(images) => rsx! {
                        Donors { images }
                    },
                    Question::Unsaved(next) => rsx! {
                        div { class: "answers",
                            button { onclick: move |_| question.set(None), {t("Отмена", "Cancel")} }
                            button {
                                onclick: move |_| {
                                    question.set(None);
                                    Recovery::for_project(editor.document.peek().path()).clear();
                                    go(editor, next);
                                },
                                {t("Не сохранять", "Don't save")}
                            }
                            button {
                                class: "primary",
                                onmounted: focus,
                                onclick: move |_| async move {
                                    question.set(None);
                                    if store(editor, false).await {
                                        go(editor, next);
                                    }
                                },
                                {t("Сохранить", "Save")}
                            }
                        }
                    },
                }
            }
        }
    }
}

/// Главная кнопка вопроса нажимается клавишей Enter.
pub async fn focus(event: MountedEvent) {
    // Без фокуса окно работает так же, только мышью.
    let _ = event.set_focus(true).await;
}
