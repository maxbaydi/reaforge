//! Рисунок элемента из темы, установленной в REAPER: тот же элемент из каждой темы
//! стоит рядом, щелчок берёт его в свою тему.

use base64::prelude::{BASE64_STANDARD, Engine};
use bridge::Found;
use dioxus::prelude::*;

use crate::editor::{Editor, Notice, editor};
use crate::files::Question;
use crate::settings;
use crate::text::t;

/// Элемент одной темы: его картинки по именам.
#[derive(Clone, Debug, PartialEq)]
struct Offer {
    theme: String,
    pictures: Vec<(String, Found)>,
}

/// Темы, в которых есть хотя бы одна из этих картинок.
fn offers(images: &[String]) -> Vec<Offer> {
    let themes = bridge::donors(&settings::color_themes());
    let offers = themes.into_iter().map(|donor| {
        let found = |image: &String| Some((image.clone(), donor.picture(image)?));
        Offer {
            pictures: images.iter().filter_map(found).collect(),
            theme: donor.name,
        }
    });
    offers.filter(|offer| !offer.pictures.is_empty()).collect()
}

impl Editor {
    /// Спрашивает, из какой темы REAPER взять рисунки этих картинок.
    pub fn ask_donor(mut self, images: Vec<String>) {
        self.question.set(Some(Question::Donor(images)));
    }

    /// Берёт рисунки одним шагом отмены. Картинка, которая не прочиталась, остаётся
    /// прежней, и окно говорит о ней.
    fn borrow(mut self, offer: &Offer) {
        let mut failed = None;
        self.change(|project| {
            for (image, picture) in &offer.pictures {
                let Found { bytes, scale } = picture;
                if let Err(error) = editing::borrow(project, image, &offer.theme, bytes, *scale) {
                    failed = Some(format!("{image}: {error}"));
                }
            }
        });
        self.question.set(None);
        if let Some(reason) = failed {
            let message = t("Рисунок не взят", "The picture was not taken");
            self.notice
                .set(Some(Notice::Failure(format!("{message}. {reason}"))));
        }
    }
}

/// Выбор темы, из которой берут рисунок элемента.
#[component]
pub fn Donors(images: Vec<String>) -> Element {
    let editor = editor();
    let mut question = editor.question;
    // Архивы читаются один раз, когда окно открылось.
    let offers = use_hook(|| offers(&images));
    rsx! {
        if offers.is_empty() {
            p { role: "status",
                {t(
                    "Ни в одной установленной теме такого рисунка нет.",
                    "No installed theme has this picture.",
                )}
            }
        }
        div { class: "donors",
            for offer in offers {
                button {
                    key: "{offer.theme}",
                    class: "donor",
                    "aria-label": "{offer.theme}",
                    onclick: {
                        let offer = offer.clone();
                        move |_| editor.borrow(&offer)
                    },
                    div { class: "frames",
                        for (image , picture) in offer.pictures.iter() {
                            img {
                                key: "{image}",
                                alt: "{image}",
                                src: "data:image/png;base64,{BASE64_STANDARD.encode(&picture.bytes)}",
                            }
                        }
                    }
                    span { "{offer.theme}" }
                }
            }
        }
        div { class: "answers",
            button { onclick: move |_| question.set(None), {t("Отмена", "Cancel")} }
        }
    }
}
