//! Окно редактора целиком.

use std::collections::HashMap;

use dioxus::html::HasFileData;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;
use project::Role;

use crate::buttons::Buttons;
use crate::canvas::{Canvas, Shield, follow};
use crate::colors::ColorList;
use crate::editor::{Notice, Tab, use_editor};
use crate::files::{self, Questions, use_files};
use crate::fonts::{self, use_fonts};
use crate::inspector::Inspector;
use crate::keys::use_keys;
use crate::look::Look;
use crate::menu::ContextMenu;
use crate::messages;
use crate::mock::ColorsPage;
use crate::overlay::Overlaid;
use crate::reference::Reference;
use crate::show::Show;
use crate::side::Side;
use crate::stage::Page;
use crate::swap::Invitation;
use crate::text::t;
use crate::theme::Theme;
use crate::top::Top;
use crate::whole::Whole;

/// Прокручивает холст к выбранному элементу, кнопке или цвету.
const REVEAL: &str = r#"
const place = document.querySelector(".stage :is([data-selected], .window-button[aria-pressed=true], .spot[data-chosen=true])");
place?.scrollIntoView({ block: "center", inline: "nearest" });
"#;
/// Поля общего холста слева и справа, в точках экрана.
const MARGINS: f32 = 32.0;

#[component]
pub fn App() -> Element {
    // Ошибка открытия видна в верхней строке, а работа начинается с шаблона.
    let mut failure = None;
    let mut editor = use_editor(|| {
        let (document, error) = files::first();
        failure = error;
        document
    });
    use_hook(|| {
        if let Some(error) = failure {
            let notice = Notice::Failure(messages::load(&error));
            editor.notice.set(Some(notice));
        }
    });
    use_files(editor);
    use_fonts(editor);
    use_keys(editor);

    let problems = use_memo(move || {
        let document = editor.document.read();
        let faults = editor.boards.read().as_ref().err().cloned();
        let faults = faults.unwrap_or_default();
        let mut problems: Vec<String> = faults
            .iter()
            .map(|problem| messages::problem(document.project(), problem))
            .collect();
        // Неизвестный рисунок уже назван проверкой проекта.
        if problems.is_empty() {
            problems.extend(editor.gallery.read().as_ref().err().map(messages::art));
        }
        problems
    });
    // Файлы шрифтов велики: стиль пересобирается, только когда меняются они.
    let own_fonts = use_memo(move || editor.document.read().project().font_files.clone());
    let font_files =
        use_memo(move || fonts::files_style(&own_fonts.read(), &editor.bundled.read()));
    let theme_font = use_memo(move || {
        let fonts = editor.fonts.read();
        fonts
            .first()
            .map(|font| fonts::css_name(&font.face))
            .unwrap_or_default()
    });
    let mut tab = editor.tab;
    let mut scrolled: CopyValue<HashMap<Tab, f64>> = use_hook(CopyValue::default);
    let page = use_memo(move || editor.stage.read().page);
    let whole = use_memo(move || editor.stage.read().whole);
    // Найденное поиском может быть за краем холста.
    use_effect(move || {
        if (editor.reveal)() {
            document::eval(REVEAL);
            editor.reveal.set(false);
        }
    });
    let look = (Tab::Look, t("Вид", "Look"));
    let theme = (Tab::Theme, t("Тема", "Theme"));
    let show = (Tab::Show, t("Показ", "View"));
    // На странице только то, что к ней относится.
    let tabs = match page() {
        Page::Panel => vec![
            look,
            (Tab::Properties, t("Свойства", "Properties")),
            theme,
            show,
        ],
        Page::Buttons => vec![look, theme, show],
        Page::Colors => vec![(Tab::Properties, t("Цвета", "Colors")), theme],
    };

    rsx! {
        div {
            class: "window",
            // Образцы картинок лежат на том же цвете, что и в REAPER.
            style: "--theme-panel:{editor.palette.read().color(Role::Panel)};--theme-font:'{theme_font}'",
            onpointermove: |event| follow(&event),
            onpointerup: move |_| editor.release(),
            onpointercancel: move |_| editor.cancel(),
            // Файлы из проводника. Пока открыт вопрос, их не принимаем.
            ondragover: move |_| {
                if !*editor.files.peek() && editor.question.peek().is_none() {
                    editor.files.set(true);
                }
            },
            ondrop: move |event| {
                event.prevent_default();
                editor.files.set(false);
                let goal = editor.over.take();
                if editor.question.peek().is_none() {
                    let paths = event.files().iter().map(|file| file.path()).collect();
                    editor.accept(paths, goal);
                }
            },
            style { {font_files} }
            if let Ok(gallery) = editor.gallery.read().as_ref() {
                for (index , style) in gallery.styles().iter().enumerate() {
                    style { key: "{index}", {style.clone()} }
                }
            }
            Top { ready: problems.read().is_empty() }
            Side {}
            div { class: "middle",
            Reference {}
            main {
                class: "stage",
                "data-testid": "stage",
                onresize: move |event| {
                    if let Ok(size) = event.get_content_box_size() {
                        editor.measure(size.width as f32 - MARGINS);
                    }
                },
                Overlaid {}
                if problems.read().is_empty() {
                    match (whole(), page()) {
                        (true, _) => rsx! {
                            Whole {}
                        },
                        (_, Page::Panel) => rsx! {
                            Canvas {}
                        },
                        (_, Page::Buttons) => rsx! {
                            Buttons {}
                        },
                        (_, Page::Colors) => rsx! {
                            ColorsPage {}
                        },
                    }
                } else {
                    div { class: "failure",
                        h1 { {t("Тему пока не собрать", "The theme cannot be built yet")} }
                        ul { role: "alert",
                            for (index , problem) in problems.read().iter().enumerate() {
                                li { key: "{index}", "{problem}" }
                            }
                        }
                    }
                }
            }
            }
            aside { class: "inspector",
                div { class: "tabs", role: "tablist",
                    for (known , name) in tabs {
                        button {
                            key: "{name}",
                            role: "tab",
                            "aria-selected": "{tab() == known}",
                            onclick: move |_| tab.set(known),
                            {name}
                        }
                    }
                }
                // Своё полотно у каждой вкладки: место прокрутки не общее.
                for current in [tab()] {
                    div {
                        key: "{current:?}",
                        class: "sections",
                        onscroll: move |event| {
                            scrolled.write().insert(current, event.scroll_top());
                        },
                        onmounted: move |event| async move {
                            let top = scrolled.peek().get(&current).copied();
                            if let Some(top) = top {
                                let place = PixelsVector2D::new(0.0, top);
                                // Не прокрутилось — вкладка откроется с начала.
                                let _ = event.scroll(place, ScrollBehavior::Instant).await;
                            }
                        },
                        match (current, page()) {
                            (Tab::Properties, Page::Colors) => rsx! {
                                ColorList {}
                            },
                            (Tab::Properties, _) => rsx! {
                                Inspector {}
                            },
                            (Tab::Look, _) => rsx! {
                                Look {}
                            },
                            (Tab::Theme, _) => rsx! {
                                Theme {}
                            },
                            (Tab::Show, _) => rsx! {
                                Show {}
                            },
                        }
                    }
                }
            }
            Shield {}
            Invitation {}
            ContextMenu {}
            Questions {}
        }
    }
}
