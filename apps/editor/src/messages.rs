//! Сообщения об ошибках на языке пользователя.

use art::ArtError;
use bridge::{BridgeError, InstallError};
use bundle::BuildError;
use catalog::Panel;
use library::IconError;
use project::{Design, Fault, LoadError, Problem, Project};

use crate::apply::ApplyError;
use crate::names;
use crate::text::t;

/// Что не так в проекте: «Треки, Мьют: недопустимое значение — Ширина».
pub fn problem(project: &Project, problem: &Problem) -> String {
    let subject = match problem.panel {
        Some(panel) => {
            let design = project.panels.get(&panel);
            place(design, panel, &problem.subject)
        }
        None => problem.subject.clone(),
    };
    match subject.is_empty() {
        true => fault(&problem.fault),
        false => format!("{subject}: {}", fault(&problem.fault)),
    }
}

fn place(design: Option<&Design>, panel: Panel, id: &str) -> String {
    let title = names::panel(panel);
    let known = design.is_some_and(|design| editing::style(design, id).is_some());
    let known = known && catalog::kind(panel, id).is_some();
    match design {
        _ if id.is_empty() => title.to_owned(),
        Some(design) if known => format!("{title}, {}", names::item(design, panel, id)),
        // У неизвестного элемента и макета названия нет, только имя в файле.
        _ => format!("{title}, {id}"),
    }
}

fn fault(fault: &Fault) -> String {
    match fault {
        Fault::UnknownElement => {
            t("такого элемента у панели нет", "the panel has no such element").into()
        }
        Fault::Repeated => t("имя уже занято", "the name is already taken").into(),
        Fault::NoCustomPart => t(
            "своему элементу не заданы надпись и действие",
            "the custom element has neither text nor an action",
        )
        .into(),
        Fault::PropertyName => t(
            "имя своего элемента не может кончаться на .color, .font или .margin",
            "a custom element name cannot end with .color, .font or .margin",
        )
        .into(),
        Fault::NoSuchProperty(property) => format!(
            "{} — {}",
            t("такого свойства у элемента нет", "the element has no such property"),
            names::property(*property)
        ),
        Fault::WrongValue(property) => format!(
            "{} — {}",
            t("недопустимое значение", "invalid value"),
            names::property(*property)
        ),
        Fault::MissingFont(number) => {
            format!("{} {number}", t("у темы нет шрифта номер", "the theme has no font number"))
        }
        Fault::NoSuchFlag(flag) => format!(
            "{} — {}",
            t("такого состояния на панели не бывает", "the panel never has this state"),
            names::flag(*flag)
        ),
        Fault::UnknownLayout(name) => {
            format!("{} «{name}»", t("нет макета", "there is no layout"))
        }
        Fault::UnknownParameter(name) => {
            format!("{} «{name}»", t("нет параметра", "there is no parameter"))
        }
        Fault::UnknownItem(name) => format!(
            "{} «{name}»",
            t("в группе указан элемент, которого на панели нет:", "the group lists a missing element:")
        ),
        Fault::SharedItem(name) => {
            format!("{} «{name}»", t("уже в другой группе:", "already in another group:"))
        }
        Fault::GroupLoop => t("группа вложена сама в себя", "the group contains itself").into(),
        Fault::UnknownViewChoice(choice) => format!(
            "{} «{choice}»",
            t(
                "у этой настройки REAPER нет значения",
                "this REAPER setting has no value"
            )
        ),
        Fault::BadPictureScale => t(
            "масштаб готовой картинки должен быть больше нуля",
            "the scale of a ready picture must be above zero",
        )
        .into(),
        Fault::BadParameter => t(
            "имя параметра — латинские буквы, цифры и «_», не занятое REAPER; границы — по порядку",
            "a parameter name takes Latin letters, digits and “_” and must not be used by REAPER; limits must be in order",
        )
        .into(),
        Fault::BadLayoutName => t(
            "имя макета пустое, содержит кавычки или кончается масштабом",
            "the layout name is empty, has quotes or ends with a scale",
        )
        .into(),
        Fault::TooManyFonts => format!(
            "{} {}",
            t("шрифтов у темы может быть не больше", "a theme can have at most this many fonts:"),
            project::MAX_FONTS
        ),
        Fault::TrackColor => t(
            "цвет трека действует только на панелях",
            "the track color works only on panels",
        )
        .into(),
        Fault::UnknownColor => t("такого цвета у REAPER нет", "REAPER has no such color").into(),
        Fault::UnknownImage => t("такой картинки у REAPER нет", "REAPER has no such image").into(),
        Fault::UnknownSkin(name) => {
            format!("{} «{name}»", t("для этой картинки нет вида", "this image has no look"))
        }
        Fault::UnknownFile(name) => {
            format!("{} «{name}»", t("в проекте нет рисунка", "the project has no picture"))
        }
    }
}

pub fn art(error: &ArtError) -> String {
    format!(
        "{} «{}» ({}): {}",
        t("рисунок не читается", "the picture cannot be read"),
        error.file,
        error.image,
        error.reason
    )
}

pub fn load(error: &LoadError) -> String {
    match error {
        LoadError::Io { path, source } => format!(
            "{} {}: {source}",
            t("Не удалось открыть", "Could not open"),
            path.display()
        ),
        LoadError::Syntax(reason) => format!(
            "{}: {reason}",
            t("Файл проекта повреждён", "The project file is damaged")
        ),
        LoadError::NotAProject => {
            t("Это не проект ReaForge", "This is not a ReaForge project").into()
        }
        LoadError::Newer { .. } => t(
            "Проект создан в более новой версии ReaForge",
            "The project was made in a newer version of ReaForge",
        )
        .into(),
    }
}

pub fn apply(project: &Project, error: &ApplyError) -> String {
    match error {
        ApplyError::Build(BuildError::Project(problems)) => {
            let problems = problems.iter().map(|known| problem(project, known));
            problems.collect::<Vec<_>>().join("; ")
        }
        ApplyError::Build(BuildError::Art(error)) => art(error),
        ApplyError::Install(error) => install(error),
        ApplyError::Bridge(error) => bridge(error),
    }
}

/// Сколько имён файлов показать в сообщении.
const LISTED: usize = 4;

/// Чем кончилась замена набора иконок.
pub fn icons_replaced(count: usize, unused: &[String], failures: &[String]) -> String {
    let done = match count {
        0 => t("Ни одна иконка не подошла", "No icon has been replaced").to_owned(),
        _ => format!("{}: {count}", t("Заменено иконок", "Icons replaced")),
    };
    let mut parts = vec![done];
    if !unused.is_empty() {
        let mut names = unused[..unused.len().min(LISTED)].join(", ");
        if unused.len() > LISTED {
            let more = t("и ещё", "and more:");
            names = format!("{names} {more} {}", unused.len() - LISTED);
        }
        let title = t("Не нашли свою кнопку", "Without a button of their own");
        parts.push(format!("{title}: {names}"));
    }
    parts.extend(failures.iter().take(LISTED).cloned());
    parts.join(". ")
}

pub fn icons(error: &IconError) -> String {
    match error {
        IconError::Offline(reason) => format!(
            "{}: {reason}",
            t(
                "Каталог иконок недоступен — проверьте соединение",
                "The icon catalogue is unavailable. Check the connection"
            )
        ),
        IconError::Refused(status) => format!(
            "{} {status}",
            t(
                "Каталог иконок ответил ошибкой",
                "The icon catalogue answered with error"
            )
        ),
        IconError::BadAnswer(reason) => format!(
            "{}: {reason}",
            t(
                "Ответ каталога иконок не разобрать",
                "The icon catalogue sent an unreadable answer"
            )
        ),
    }
}

fn install(error: &InstallError) -> String {
    match error {
        InstallError::BadName(name) => format!(
            "{} — «{name}»",
            t(
                "Имя темы не подходит для файла",
                "The theme name cannot be a file name"
            )
        ),
        InstallError::BadPath(path) => format!(
            "{} — «{path}»",
            t("Недопустимый путь файла темы", "Invalid theme file path")
        ),
        InstallError::NameTaken(name) => match t(true, false) {
            true => format!("Тема «{name}» уже есть и создана не в ReaForge — выберите другое имя"),
            false => format!(
                "The theme “{name}” already exists and was not made in ReaForge. Choose another name"
            ),
        },
        InstallError::Io { path, source } => format!(
            "{} {}: {source}",
            t("Не удалось записать", "Could not write"),
            path.display()
        ),
    }
}

fn bridge(error: &BridgeError) -> String {
    match error {
        BridgeError::NotRunning => t("REAPER не запущен", "REAPER is not running").into(),
        BridgeError::StillLoading => t("REAPER ещё загружается", "REAPER is still loading").into(),
        BridgeError::NoAnswer => t(
            "REAPER не ответил — возможно, в нём открыто окно с вопросом",
            "REAPER did not answer. It may be showing a dialog",
        )
        .into(),
        BridgeError::Refused(reason) => {
            format!("{}: {reason}", t("REAPER отказал", "REAPER refused"))
        }
        BridgeError::Io { path, source } => format!(
            "{} {}: {source}",
            t(
                "Не удалось связаться с REAPER через",
                "Could not reach REAPER through"
            ),
            path.display()
        ),
    }
}
