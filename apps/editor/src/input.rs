//! Поле ввода, которое не спорит с набором.
//!
//! Окно получает правки с опозданием. Если на каждую букву записывать в поле то,
//! что оно само только что прислало, запоздавшая запись сотрёт следующие буквы.
//! Поэтому [`Input`] помнит, что набрано, и пишет в поле лишь то, что пришло не из
//! него: отмену, другой выбранный элемент, число, исправленное по пределам.

use dioxus::prelude::*;

/// Что вводят.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Text,
    Number,
    Range,
    Color,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Range => "range",
            Self::Color => "color",
        }
    }

    /// В поле уже стоит это значение, пусть и записанное иначе: `1.50` и `1.5`.
    fn holds(self, typed: &str, value: &str) -> bool {
        let numbers = || Some((typed.parse::<f32>().ok()?, value.parse::<f32>().ok()?));
        typed == value
            || self.is_numeric() && numbers().is_some_and(|(typed, value)| typed == value)
    }

    /// Набрано до конца. О недописанном числе — `30.` или `-` — браузер сообщает
    /// пустой строкой.
    fn is_complete(self, text: &str) -> bool {
        !self.is_numeric() || text.parse::<f32>().is_ok()
    }

    fn is_numeric(self) -> bool {
        matches!(self, Self::Number | Self::Range)
    }
}

/// Что стоит в поле.
struct State {
    /// Набранное; недописанное число сюда не попадает.
    typed: String,
    /// Что окно записало в него последним.
    written: String,
    writes: u32,
}

/// Поле ввода. Всё, что не перечислено, — обычные атрибуты `input`.
#[component]
pub fn Input(
    #[props(default)] kind: Kind,
    /// Название для чтения вслух.
    name: String,
    value: String,
    /// Каждая правка.
    #[props(default)]
    oninput: EventHandler<String>,
    /// Правка закончена: Enter, уход из поля, отпущенный ползунок.
    #[props(default)]
    onchange: EventHandler<String>,
    #[props(default)] onkeydown: EventHandler<KeyboardEvent>,
    #[props(default)] onmounted: EventHandler<MountedEvent>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let mut state = use_hook(|| {
        CopyValue::new(State {
            typed: value.clone(),
            written: value.clone(),
            writes: 0,
        })
    });
    // Законченная правка проверяется ещё раз: негодное значение сменяется прежним.
    let mut finished = use_signal(|| ());
    finished.read();
    if !kind.holds(&state.read().typed, &value) {
        let writes = state.read().writes + 1;
        state.set(State {
            typed: value.clone(),
            written: value,
            writes,
        });
    }
    // Обработчики постоянны: новый обработчик перерисовал бы поле.
    let oninput = use_callback(move |text: String| {
        if kind.is_complete(&text) {
            state.write().typed.clone_from(&text);
        }
        oninput.call(text);
    });
    let onchange = use_callback(move |text: String| {
        state.write().typed.clone_from(&text);
        onchange.call(text);
        finished.set(());
    });
    let onkeydown = use_callback(move |event| onkeydown.call(event));
    let onmounted = use_callback(move |event| onmounted.call(event));
    rsx! {
        Field {
            kind,
            name,
            written: state.read().written.clone(),
            writes: state.read().writes,
            oninput,
            onchange,
            onkeydown,
            onmounted,
            attributes,
        }
    }
}

/// Сам `input`. Каждая его перерисовка записывает в него значение, поэтому он
/// отдельный: набор текста его не перерисовывает.
#[component]
fn Field(
    kind: Kind,
    name: String,
    written: String,
    /// Который раз окно пишет в поле: и прежнее значение бывает новой записью.
    writes: u32,
    oninput: EventHandler<String>,
    onchange: EventHandler<String>,
    onkeydown: EventHandler<KeyboardEvent>,
    onmounted: EventHandler<MountedEvent>,
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        input {
            r#type: kind.name(),
            "aria-label": "{name}",
            value: "{written}",
            oninput: move |event| oninput.call(event.value()),
            onchange: move |event| onchange.call(event.value()),
            onkeydown,
            onmounted,
            ..attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;

    #[test]
    fn a_number_may_be_written_in_different_ways() {
        for (typed, value) in [("1.50", "1.5"), ("20.0", "20"), ("007", "7"), ("", "")] {
            assert!(Kind::Number.holds(typed, value), "{typed} и {value}");
        }
        for (typed, value) in [("99", "20"), ("", "9"), ("1", "")] {
            assert!(!Kind::Number.holds(typed, value), "{typed} и {value}");
        }
    }

    #[test]
    fn a_number_is_not_ready_until_it_can_be_read() {
        assert!(Kind::Number.is_complete("30.05"));
        assert!(
            !Kind::Number.is_complete(""),
            "так браузер сообщает о «30.»"
        );
        assert!(Kind::Text.is_complete(""), "пустой поиск — обычное дело");
    }

    #[test]
    fn text_is_compared_letter_by_letter() {
        assert!(Kind::Text.holds("1.0", "1.0"));
        assert!(!Kind::Text.holds("1.0", "1"), "«1.0» и «1» — разные имена");
        assert!(!Kind::Color.holds("#FFFFFF", "#ffffff"));
    }
}
