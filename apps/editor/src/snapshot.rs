//! Цвета со снимка: палитра подбирается по картинке чужой программы, а щелчки по
//! ней уточняют найденное.

use std::path::{Path, PathBuf};

use base64::prelude::{BASE64_STANDARD, Engine};
use dioxus::prelude::*;
use project::{Palette, Role};
use rfd::AsyncFileDialog;
use serde::Deserialize;
use theme_io::Color;

use crate::editor::{Editor, Notice, editor};
use crate::files::{Question, extension, file_name, focus};
use crate::paint::role;
use crate::settings;
use crate::text::t;
use crate::theme::role_groups;

/// Виды снимков: их читает движок страниц.
const FORMATS: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];

/// Снимок остаётся в окне, пока его не сменят: к нему возвращаются не раз.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    /// Адрес картинки для движка страниц.
    source: String,
    /// Подобранная палитра. `None` — снимок ещё не разобран.
    palette: Option<Palette>,
    /// Файл, из которого он взят. У вставленного из буфера файла нет.
    file: Option<PathBuf>,
}

impl Snapshot {
    pub fn new(source: String, file: Option<PathBuf>) -> Self {
        Self {
            source,
            palette: None,
            file,
        }
    }

    /// Снимок из файла. Адрес несёт саму картинку: файл могут убрать.
    pub fn read(path: &Path) -> std::io::Result<Self> {
        let data = BASE64_STANDARD.encode(std::fs::read(path)?);
        let source = format!("data:image/{};base64,{data}", extension(path));
        Ok(Self::new(source, Some(path.to_owned())))
    }

    /// Эталон, который стоял над холстом в прошлый раз. Пропавший файл — не
    /// ошибка: программа открывается без эталона.
    pub fn remembered() -> Option<Self> {
        let file = settings::load().reference?;
        Self::read(&file).ok()
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }
}

/// Рисует снимок, присылает его точки, а потом — цвет под каждым щелчком. Лупа
/// показывает точки рядом с указателем: буквы и лампы на снимке мелкие.
const VIEWER: &str = r##"
const source = await dioxus.recv();
const canvas = document.querySelector(".snapshot canvas");
const loupe = document.querySelector(".snapshot .loupe");
const picture = new Image();
picture.src = source;
try {
  await picture.decode();
} catch {
  dioxus.send({ kind: "unreadable" });
  return;
}
canvas.width = picture.naturalWidth;
canvas.height = picture.naturalHeight;
const pen = canvas.getContext("2d", { willReadFrequently: true });
pen.drawImage(picture, 0, 0);

// Уменьшенная копия без сглаживания: смешанных цветов в ней нет.
const SIDE = 640;
const ratio = Math.min(1, SIDE / Math.max(canvas.width, canvas.height));
const [width, height] = [canvas.width, canvas.height].map((side) => Math.max(1, Math.round(side * ratio)));
const small = new OffscreenCanvas(width, height).getContext("2d");
small.imageSmoothingEnabled = false;
small.drawImage(canvas, 0, 0, width, height);
const { data } = small.getImageData(0, 0, width, height);
let text = "";
for (let at = 0; at < data.length; at += 4) {
  if (data[at + 3] === 255) text += String.fromCharCode(data[at], data[at + 1], data[at + 2]);
}
dioxus.send({ kind: "pixels", data: btoa(text) });

const place = (event) => [
  Math.min(canvas.width - 1, Math.max(0, Math.floor((event.offsetX * canvas.width) / canvas.clientWidth))),
  Math.min(canvas.height - 1, Math.max(0, Math.floor((event.offsetY * canvas.height) / canvas.clientHeight))),
];
const glass = loupe.getContext("2d");
glass.imageSmoothingEnabled = false;
const SEEN = 11;
canvas.addEventListener("pointermove", (event) => {
  const [x, y] = place(event);
  const middle = (SEEN - 1) / 2;
  glass.clearRect(0, 0, loupe.width, loupe.height);
  glass.drawImage(canvas, x - middle, y - middle, SEEN, SEEN, 0, 0, loupe.width, loupe.height);
  const cell = loupe.width / SEEN;
  glass.strokeStyle = "#fff";
  glass.strokeRect(middle * cell + 0.5, middle * cell + 0.5, cell - 1, cell - 1);
  loupe.hidden = false;
  loupe.style.translate = `${canvas.offsetLeft + event.offsetX}px ${canvas.offsetTop + event.offsetY}px`;
});
canvas.addEventListener("pointerleave", () => (loupe.hidden = true));
canvas.addEventListener("pointerdown", (event) => {
  if (event.button !== 0) return;
  const [r, g, b] = pen.getImageData(...place(event), 1, 1).data;
  dioxus.send({ kind: "color", rgb: [r, g, b] });
});
await new Promise(() => {});
"##;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum Answer {
    Unreadable,
    /// Точки снимка по три байта, в base64.
    Pixels {
        data: String,
    },
    Color {
        rgb: [u8; 3],
    },
}

/// Снимок ли это, а не иконка: у иконки PNG знакомое имя.
pub fn is_snapshot(path: &Path) -> bool {
    let kind = extension(path);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    FORMATS.contains(&&*kind) && (kind != "png" || library::Purpose::of(&stem).is_none())
}

impl Editor {
    /// Открывает окно подбора: с прежним снимком или с приглашением выбрать его.
    pub fn show_snapshot(mut self) {
        self.question.set(Some(Question::Snapshot));
    }

    /// Новый снимок. Пока над холстом стоит эталон, снимок молча заменяет его;
    /// иначе открывается подбор цветов.
    pub fn take_snapshot(mut self, snapshot: Snapshot) {
        let is_reference = *self.reference.peek();
        self.snapshot.set(Some(snapshot));
        match is_reference {
            true => self.remember_reference(),
            false => self.show_snapshot(),
        }
    }

    /// Снимок из буфера обмена.
    pub fn fit_snapshot(self, source: String) {
        self.take_snapshot(Snapshot::new(source, None));
    }

    /// Снимок из файла.
    pub fn read_snapshot(mut self, path: &Path) {
        match Snapshot::read(path) {
            Ok(snapshot) => self.take_snapshot(snapshot),
            Err(error) => {
                let message = t("Снимок не читается", "The screenshot cannot be read");
                let notice = format!("{message} «{}»: {error}", file_name(path));
                self.notice.set(Some(Notice::Failure(notice)));
            }
        }
    }

    fn unreadable_snapshot(mut self) {
        let message = t(
            "Это не картинка или она повреждена",
            "This is not a picture, or it is damaged",
        );
        self.snapshot.set(None);
        self.question.set(None);
        self.notice.set(Some(Notice::Failure(message.to_owned())));
    }
}

pub async fn ask_snapshot(editor: Editor) {
    let dialog = AsyncFileDialog::new()
        .add_filter("PNG, JPG, WebP, BMP", &FORMATS)
        .set_parent(&*dioxus::desktop::window().window);
    if let Some(file) = dialog.pick_file().await {
        editor.read_snapshot(file.path());
    }
}

/// Окно подбора палитры.
#[component]
pub fn Fitting() -> Element {
    let editor = editor();
    let mut question = editor.question;
    let source = use_memo(move || {
        let snapshot = editor.snapshot.read();
        snapshot.as_ref().map(|snapshot| snapshot.source.clone())
    });
    let palette = editor.snapshot.read().clone();
    let palette = palette.and_then(|snapshot| snapshot.palette);
    let is_ready = palette.is_some();
    let apply = move |_| {
        if let Some(palette) = palette.clone() {
            question.set(None);
            editor.change(|project| project.palette = palette);
        }
    };
    rsx! {
        // Ключ меняется вместе со снимком: просмотр начинается заново.
        for source in source() {
            Viewer { key: "{source}", source }
        }
        div { class: "answers",
            button {
                class: "aside",
                onmounted: move |event| async move {
                    if !is_ready {
                        focus(event).await;
                    }
                },
                onclick: move |_| ask_snapshot(editor),
                {t("Выбрать файл…", "Choose a file…")}
            }
            if source().is_some() {
                button { class: "aside", onclick: move |_| editor.keep_reference(),
                    {t("Оставить эталоном", "Keep as the reference")}
                }
            }
            button { onclick: move |_| question.set(None), {t("Отмена", "Cancel")} }
            button { class: "primary", disabled: !is_ready, onclick: apply,
                {t("Применить", "Apply")}
            }
        }
    }
}

/// Снимок и цвета, которые с него взяты.
#[component]
fn Viewer(source: String) -> Element {
    let editor = editor();
    let mut snapshot = editor.snapshot;
    let mut chosen = use_signal(|| Role::Ground);
    let watch = move |_| {
        let source = source.clone();
        async move {
            let mut viewer = document::eval(VIEWER);
            // Окно закрыли раньше, чем оно успело показаться.
            if viewer.send(source).is_err() {
                return;
            }
            while let Ok(answer) = viewer.recv::<Answer>().await {
                match answer {
                    Answer::Unreadable => editor.unreadable_snapshot(),
                    Answer::Pixels { data } => {
                        let bytes = BASE64_STANDARD.decode(data).unwrap_or_default();
                        let (pixels, _) = bytes.as_chunks();
                        let palette = library::palette_of(pixels, &editor.palette.peek());
                        if let Some(shown) = snapshot.write().as_mut()
                            && shown.palette.is_none()
                        {
                            shown.palette = palette;
                        }
                    }
                    Answer::Color { rgb: [r, g, b] } => {
                        let role = *chosen.peek();
                        let mut snapshot = snapshot.write();
                        let palette = snapshot.as_mut().and_then(|known| known.palette.as_mut());
                        if let Some(palette) = palette {
                            palette.set(role, Color::new(r, g, b));
                            chosen.set(next(role));
                        }
                    }
                }
            }
        }
    };
    let palette = snapshot.read().clone();
    let palette = palette.and_then(|snapshot| snapshot.palette);
    rsx! {
        div { class: "snapshot",
            div { class: "picture", onmounted: watch,
                canvas { role: "img", "aria-label": t("Снимок", "Screenshot") }
                canvas { class: "loupe", hidden: true, width: "121", height: "121" }
            }
            div { class: "found-colors",
                for (title , roles) in role_groups() {
                    h3 { key: "{title}", {title} }
                    for known in roles.iter().copied() {
                        FoundColor {
                            key: "{known:?}",
                            known,
                            color: palette.as_ref().map(|palette| palette.color(known)),
                            is_chosen: chosen() == known,
                            onclick: move |()| chosen.set(known),
                        }
                    }
                }
            }
        }
    }
}

/// Назначение, которое ждёт цвета после этого.
fn next(role: Role) -> Role {
    let mut roles = role_groups().into_iter().flat_map(|(_, roles)| roles);
    let _ = roles.find(|known| **known == role);
    roles.next().copied().unwrap_or(role)
}

#[component]
fn FoundColor(
    known: Role,
    color: Option<Color>,
    is_chosen: bool,
    onclick: EventHandler<()>,
) -> Element {
    let color = color.map(|color| color.to_string()).unwrap_or_default();
    rsx! {
        button {
            class: "found-color",
            "aria-label": role(known),
            "aria-pressed": "{is_chosen}",
            "data-color": "{color}",
            onclick: move |_| onclick.call(()),
            i { style: "background:{color}" }
            {role(known)}
        }
    }
}
