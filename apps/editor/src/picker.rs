//! Свой цвет: код на виду, площадка насыщенности и яркости, оттенок.

use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;
use theme_io::Color;

use crate::canvas::is_primary;
use crate::editor::{Notice, editor};
use crate::icon::{self, Icon};
use crate::input::{Input, Kind};
use crate::text::t;

const LAST_HUE: f32 = 359.0;

/// Цвет, каким его выбирают: оттенок в градусах, насыщенность и яркость от 0 до 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tone {
    hue: f32,
    depth: f32,
    light: f32,
}

impl Tone {
    fn of(color: Color) -> Self {
        let [r, g, b] = [color.r, color.g, color.b].map(|channel| f32::from(channel) / 255.0);
        let (light, least) = (r.max(g).max(b), r.min(g).min(b));
        let range = light - least;
        let sector = if range == 0.0 {
            0.0
        } else if light == r {
            ((g - b) / range).rem_euclid(6.0)
        } else if light == g {
            (b - r) / range + 2.0
        } else {
            (r - g) / range + 4.0
        };
        Self {
            hue: sector * 60.0,
            depth: if light == 0.0 { 0.0 } else { range / light },
            light,
        }
    }

    fn color(self) -> Color {
        let sector = self.hue / 60.0;
        let channel = |offset: f32| {
            let place = (offset + sector).rem_euclid(6.0);
            let part = place.min(4.0 - place).clamp(0.0, 1.0);
            (self.light * (1.0 - self.depth * part) * 255.0).round() as u8
        };
        Color::new(channel(5.0), channel(3.0), channel(1.0))
    }

    /// Положение площадки для этого цвета. У серого нет оттенка, а у чёрного и
    /// насыщенности: они остаются прежними.
    fn follow(self, color: Color) -> Self {
        if self.color() == color {
            return self;
        }
        let new = Self::of(color);
        Self {
            hue: if new.depth == 0.0 { self.hue } else { new.hue },
            ..new
        }
    }
}

/// Сколько полей с кодом уже открыто: по номеру название находит свой код.
static FIELDS: AtomicU32 = AtomicU32::new(0);

/// Так страница отвечает, когда системной пипетки нет.
const MISSING: &str = "none";

/// Системная пипетка: человек щёлкает по любой точке экрана — по эталону, холсту
/// или чужой программе. Отказ (Esc) — пустой ответ.
const PIPETTE: &str = r#"
if (!window.EyeDropper) {
  dioxus.send("none");
} else {
  try {
    dioxus.send((await new EyeDropper().open()).sRGBHex);
  } catch {
    dioxus.send("");
  }
}
"#;

/// Цвет без прозрачности: образец, который открывает площадку, код и пипетка.
#[component]
pub fn ColorField(name: String, value: Color, onchange: EventHandler<Color>) -> Element {
    let editor = editor();
    let mut open = use_signal(|| false);
    let id = use_hook(|| format!("code-{}", FIELDS.fetch_add(1, Ordering::Relaxed)));
    let choose = t("выбрать цвет", "choose a color");
    // Код заменяют целиком: щелчок по названию выделяет его весь.
    let select = {
        let id = id.clone();
        move |_| {
            document::eval(&format!(r#"document.getElementById("{id}").select()"#));
        }
    };
    let pipette = t("пипетка", "eyedropper");
    let pick = move |_| async move {
        let mut screen = document::eval(PIPETTE);
        match screen.recv::<String>().await.as_deref() {
            Ok(MISSING) => {
                let message = t(
                    "Пипетка недоступна в этой системе",
                    "The eyedropper is not available on this system",
                );
                let mut notice = editor.notice;
                notice.set(Some(Notice::Failure(message.to_owned())));
            }
            Ok(code) => {
                // Отказ приходит пустой строкой: она не цвет.
                if let Ok(color) = code.parse() {
                    editor.finish();
                    onchange.call(color);
                    editor.finish();
                }
            }
            Err(_) => {}
        }
    };
    rsx! {
        div { class: "field color",
            label { r#for: "{id}", onclick: select, "{name}" }
            div { class: "code",
                button {
                    "aria-label": "{name}: {choose}",
                    "aria-expanded": "{open}",
                    style: "background:{value}",
                    onclick: move |_| open.toggle(),
                }
                Input {
                    kind: Kind::Color,
                    id: "{id}",
                    name: "{name}",
                    value: "{value}",
                    oninput: move |text: String| {
                        if let Ok(color) = text.parse() {
                            onchange.call(color);
                        }
                    },
                    onchange: move |_| editor.finish(),
                }
                button {
                    class: "pipette",
                    title: t("Взять цвет с экрана", "Pick a color from the screen"),
                    "aria-label": "{name}: {pipette}",
                    onclick: pick,
                    Icon { drawing: icon::PIPETTE }
                }
            }
        }
        if open() {
            Picker { value, onchange }
        }
    }
}

/// Прокручивает к только что раскрытому, если его не видно целиком. `scroll_to` из
/// Dioxus 0.7 не годится: он теряет «если не видно» и всегда уводит к началу.
const REVEAL: &str = r#"
for (const area of document.querySelectorAll("[data-unseen]")) {
  area.removeAttribute("data-unseen");
  area.scrollIntoView({ block: "nearest" });
}
"#;

/// Показывает раскрытое целиком: у нижнего края колонки его было бы не видно.
/// Раскрытое помечено `data-unseen`.
pub fn reveal(_: MountedEvent) {
    document::eval(REVEAL);
}

#[component]
fn Picker(value: Color, onchange: EventHandler<Color>) -> Element {
    let editor = editor();
    let mut kept = use_hook(|| CopyValue::new(Tone::of(value)));
    let mut size = use_signal(|| (1.0, 1.0));
    let mut held = use_signal(|| false);
    let tone = kept.peek().follow(value);
    kept.set(tone);
    let set = use_callback(move |tone: Tone| {
        kept.set(tone);
        onchange.call(tone.color());
    });
    let aim = move |event: &PointerEvent| {
        let at = event.element_coordinates();
        let (width, height) = *size.peek();
        // Копия, а не ссылка: `set` запишет сюда же новый тон.
        let tone = *kept.peek();
        set.call(Tone {
            depth: (at.x / width).clamp(0.0, 1.0) as f32,
            light: 1.0 - (at.y / height).clamp(0.0, 1.0) as f32,
            ..tone
        });
    };
    let release = move |_| {
        if held() {
            held.set(false);
            editor.finish();
        }
    };
    let pure = Tone {
        depth: 1.0,
        light: 1.0,
        ..tone
    };
    rsx! {
        div { class: "picker", "data-unseen": "true", onmounted: reveal,
            div {
                class: "tones",
                // Пока кнопка нажата, указатель принадлежит площадке и за её краем.
                "data-holds": "true",
                style: "--pure:{pure.color()}",
                onresize: move |event| {
                    if let Ok(new) = event.get_border_box_size() {
                        size.set((new.width.max(1.0), new.height.max(1.0)));
                    }
                },
                onpointerdown: move |event| {
                    if is_primary(&event) {
                        held.set(true);
                        aim(&event);
                    }
                },
                onpointermove: move |event| {
                    if held() {
                        aim(&event);
                    }
                },
                onpointerup: release,
                onpointercancel: release,
                i {
                    style: "left:{tone.depth * 100.0}%;top:{(1.0 - tone.light) * 100.0}%;background:{value}",
                }
            }
            Input {
                kind: Kind::Range,
                class: "hue",
                name: t("Оттенок", "Hue"),
                min: "0",
                max: "{LAST_HUE}",
                value: "{tone.hue.round().min(LAST_HUE)}",
                oninput: move |text: String| {
                    if let Ok(hue) = text.parse() {
                        let tone = *kept.peek();
                        set.call(Tone { hue, ..tone });
                    }
                },
                onchange: move |_| editor.finish(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(text: &str) -> Color {
        text.parse().unwrap()
    }

    #[test]
    fn a_tone_gives_the_same_color_back() {
        for text in [
            "#000000", "#ffffff", "#ff0000", "#123456", "#fedcba", "#2b2c31", "#08ff10",
        ] {
            assert_eq!(Tone::of(color(text)).color(), color(text), "{text}");
        }
    }

    #[test]
    fn a_gray_color_does_not_lose_the_hue() {
        let blue = Tone::of(color("#0080ff"));
        for text in ["#000000", "#808080", "#ffffff"] {
            assert_eq!(blue.follow(color(text)).hue, blue.hue, "{text}");
        }
        assert_eq!(blue.follow(color("#ff0000")).hue, 0.0);
    }
}
