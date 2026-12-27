//! Клавиши окна.
//!
//! Слушатель живёт на странице, а не на элементе: клавиши работают, где бы ни
//! был фокус. В полях ввода остаются только команды файлов и поиск — всё
//! прочее нужно самому полю.

use dioxus::prelude::*;

use crate::editor::Editor;
use crate::files::{self, Question};
use crate::stage::Page;

/// Называет нажатие словом вроде `ctrl+shift+z`. Буквы берутся по месту клавиши,
/// поэтому раскладка не важна.
const LISTENER: &str = r#"
const COMMANDS = new Set([
  "ctrl+z", "ctrl+y", "ctrl+shift+z", "ctrl+a", "ctrl+d", "ctrl+g", "ctrl+shift+g",
  "ctrl+equal", "ctrl+minus", "ctrl+numpadadd", "ctrl+numpadsubtract",
  "delete", "backspace", "escape",
  "arrowleft", "arrowright", "arrowup", "arrowdown",
  "shift+arrowleft", "shift+arrowright", "shift+arrowup", "shift+arrowdown",
]);
const FILES = new Set(["ctrl+f", "ctrl+s", "ctrl+shift+s", "ctrl+o", "ctrl+n"]);
// Обновление страницы потеряло бы окно.
const FORBIDDEN = new Set(["f5", "ctrl+r", "ctrl+shift+r", "ctrl+f5"]);
const FIELD = "input:not([type=checkbox], [type=button]), textarea, select";
const PICTURE = "picture:";

const name = (event) => {
  const key = event.code.replace(/^Key/, "").toLowerCase();
  const held = [event.ctrlKey || event.metaKey ? "ctrl" : "", event.shiftKey ? "shift" : ""];
  return [...held.filter(Boolean), key].join("+");
};
const isTyping = (event) => event.target instanceof Element && event.target.matches(FIELD);

window.addEventListener("keydown", (event) => {
  if (event.altKey) return;
  const command = name(event);
  const closesMenu = command === "escape" && event.target.closest?.("[role=menu]");
  const isKnown = FILES.has(command) || (COMMANDS.has(command) && !isTyping(event)) || closesMenu;
  if (isKnown || FORBIDDEN.has(command)) event.preventDefault();
  if (isKnown) dioxus.send(command);
});
window.addEventListener("keyup", (event) => {
  if (event.code.startsWith("Arrow") && !isTyping(event)) dioxus.send("release");
});
window.addEventListener("wheel", (event) => {
  if (!event.ctrlKey) return;
  event.preventDefault();
  dioxus.send(event.deltaY < 0 ? "ctrl+equal" : "ctrl+minus");
}, { passive: false });
// Снимок из буфера обмена. Сама картинка остаётся на странице.
window.addEventListener("paste", (event) => {
  const items = [...(event.clipboardData?.items ?? [])];
  const picture = items.find((item) => item.type.startsWith("image/"))?.getAsFile();
  if (!picture) return;
  event.preventDefault();
  dioxus.send(PICTURE + URL.createObjectURL(picture));
});
// Пока кнопка нажата, указатель принадлежит площадке, даже если вышел за её край.
window.addEventListener("pointerdown", (event) => {
  const area = event.target.closest?.("[data-holds]");
  if (area && event.button === 0) area.setPointerCapture(event.pointerId);
}, true);
await new Promise(() => {});
"#;

/// Так начинается сообщение о вставленной картинке; дальше — её адрес.
const PICTURE: &str = "picture:";

/// Сдвиг стрелкой, в пикселях темы: обычный и с Shift.
const STEP: f32 = 1.0;
const LEAP: f32 = 10.0;

pub fn use_keys(editor: Editor) {
    use_future(move || async move {
        let mut keys = document::eval(LISTENER);
        while let Ok(key) = keys.recv::<String>().await {
            let is_asked = editor.question.peek().is_some();
            if let Some(source) = key.strip_prefix(PICTURE) {
                paste(editor, source);
            } else if !is_asked {
                press(editor, &key);
            } else if key == "escape" {
                // На остальное отвечают кнопками.
                files::dismiss(editor);
            }
        }
    });
}

/// Вставленный снимок открывает подбор цветов, если окно не ждёт другого ответа.
fn paste(mut editor: Editor, source: &str) {
    if matches!(*editor.question.peek(), None | Some(Question::Snapshot)) {
        editor.menu.set(None);
        editor.fit_snapshot(source.to_owned());
    }
}

fn press(mut editor: Editor, key: &str) {
    let is_dragging = editor.drag.peek().is_some();
    let has_panel = editor.stage.peek().page == Page::Panel;
    if editor.menu.peek().is_some() && !matches!(key, "ctrl+z" | "ctrl+y" | "ctrl+shift+z") {
        // Стрелки и Delete не должны менять панель под открытым меню, а отменить
        // выбранный в нём цвет можно, не закрывая его.
        editor.menu.set(None);
        return;
    }
    match key {
        "escape" if is_dragging => editor.cancel(),
        "escape" if editor.crop.peek().is_some() => editor.stop_crop(),
        // Остальное подождёт, пока кнопка мыши не отпущена.
        _ if is_dragging => {}
        "ctrl+f" => {
            if let Some(finder) = editor.finder.peek().clone() {
                spawn(async move {
                    // Без фокуса поиск работает так же, только мышью.
                    let _ = finder.set_focus(true).await;
                });
            }
        }
        "ctrl+s" => files::save(editor),
        "ctrl+shift+s" => files::save_as(editor),
        "ctrl+o" => files::open(editor),
        "ctrl+n" => files::new(editor),
        "ctrl+z" => editor.undo(),
        "ctrl+y" | "ctrl+shift+z" => editor.redo(),
        "ctrl+equal" | "ctrl+numpadadd" => editor.stage.write().zoom_step(true),
        "ctrl+minus" | "ctrl+numpadsubtract" => editor.stage.write().zoom_step(false),
        // Дальше — работа с элементами панели.
        _ if !has_panel => {}
        "escape" => editor.select_parent(),
        "ctrl+a" => editor.select_all(),
        "ctrl+d" => editor.duplicate_selected(),
        "ctrl+g" => editor.group_selected(None),
        "ctrl+shift+g" => editor.ungroup_selected(),
        "delete" | "backspace" => editor.remove_selected(),
        "release" => editor.finish(),
        arrow => {
            let (step, arrow) = match arrow.strip_prefix("shift+") {
                Some(arrow) => (LEAP, arrow),
                None => (STEP, arrow),
            };
            match arrow {
                "arrowleft" => editor.nudge(-step, 0.0),
                "arrowright" => editor.nudge(step, 0.0),
                "arrowup" => editor.nudge(0.0, -step),
                "arrowdown" => editor.nudge(0.0, step),
                _ => {}
            }
        }
    }
}
