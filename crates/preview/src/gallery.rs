//! Картинки темы, готовые к показу в окне.
//!
//! Картинки лежат в стилях, а не в разметке: когда меняется размер панели, окно
//! передвигает элементы и ничего не загружает заново.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::num::NonZero;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use art::{ArtError, KNOB_FRAMES, Plan, Slot, Sprite, png};
use base64::prelude::{BASE64_STANDARD, Engine};
use catalog::{Flag, Format, Panel};
use project::Scale;
use theme_io::Margins;

use crate::shown;

/// Доля хода фейдера громкости при 0 дБ: столько же показывает REAPER.
pub(crate) const VOLUME_POSITION: f32 = 0.7167;
const CENTER: f32 = 0.5;

/// Общий фон размера такта, выделения и скорости в транспорте.
const GROUP: &str = "transport_group_bg";
const GROUPED: [&str; 3] = ["curtimesig", "sel", "rate"];

/// Копия стоит одного счётчика; сравниваются галереи по происхождению.
#[derive(Clone, Debug)]
pub struct Gallery(Rc<Inner>);

#[derive(Debug)]
struct Inner {
    slots: Vec<Slot>,
    styles: Vec<String>,
    shots: BTreeMap<String, Shot>,
}

/// Картинка, для которой в стилях есть класс.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shot {
    pub class: String,
    pub format: Format,
    /// Размер одного кадра.
    pub width: f32,
    pub height: f32,
    /// Неподвижные края, а у движка — выступы тени.
    pub margins: Margins,
}

impl PartialEq for Gallery {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Gallery {
    pub fn new(plan: &Plan, scale: Scale) -> Result<Self, ArtError> {
        let slots = plan.slots().to_vec();
        let mut styles = Vec::with_capacity(slots.len());
        let mut shots = BTreeMap::new();
        for (slot, drawn) in slots.iter().zip(draw(plan, scale)) {
            let (style, shot) = drawn?;
            styles.push(style);
            shots.insert(slot.image.clone(), shot);
        }
        Ok(Self(Rc::new(Inner {
            slots,
            styles,
            shots,
        })))
    }

    /// Стили с картинками, по одному на каждую из [`slots`](Self::slots): окно
    /// держит их в отдельных тегах и обновляет только изменившиеся.
    pub fn styles(&self) -> &[String] {
        &self.0.styles
    }

    /// Что нарисовано и для каких элементов.
    pub fn slots(&self) -> &[Slot] {
        &self.0.slots
    }

    /// Задаёт ли тема эту картинку. Если нет, место рисует сам REAPER.
    pub fn is_own(&self, image: &str) -> bool {
        let mut slots = self.0.slots.iter();
        slots.any(|slot| slot.image == image && !slot.is_spare())
    }

    /// Картинка, которую REAPER кладёт под элемент сам, если она в теме есть.
    pub fn under(&self, panel: Panel, element: &str) -> Option<&'static str> {
        let is_grouped = panel == Panel::Transport && GROUPED.contains(&element);
        (is_grouped && self.is_own(GROUP)).then_some(GROUP)
    }

    pub fn contains(&self, image: &str) -> bool {
        self.0.shots.contains_key(image)
    }

    /// Состояния трека, от которых зависят картинки элемента, а без имени — фон
    /// самой панели.
    pub fn flags(panel: Panel, element: &str) -> impl Iterator<Item = Flag> {
        shown::flags(panel, element)
    }

    /// Картинка фона самой панели в этом состоянии.
    pub fn frame(panel: Panel, flags: &BTreeSet<Flag>) -> &'static str {
        shown::frame(panel, flags)
    }

    pub(crate) fn shot(&self, image: &str) -> Option<&Shot> {
        self.0.shots.get(image)
    }
}

/// Рисует картинки плана во все ядра процессора: иначе ползунок, который меняет
/// вид всех кнопок сразу, отставал бы от мыши.
fn draw(plan: &Plan, scale: Scale) -> Vec<Result<(String, Shot), ArtError>> {
    let slots = plan.slots();
    let workers = thread::available_parallelism().map_or(1, NonZero::get);
    let next = AtomicUsize::new(0);
    // Картинки разной сложности, поэтому следующую берёт тот, кто освободился.
    let work = || {
        let mut drawn = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(slot) = slots.get(index) else {
                return drawn;
            };
            drawn.push((index, shot(plan, index, slot, scale)));
        }
    };
    let mut drawn: Vec<_> = thread::scope(|scope| {
        let workers = workers.min(slots.len());
        let threads: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        let parts = threads.into_iter().flat_map(|thread| match thread.join() {
            Ok(part) => part,
            Err(panic) => std::panic::resume_unwind(panic),
        });
        parts.collect()
    });
    drawn.sort_by_key(|(index, _)| *index);
    drawn.into_iter().map(|(_, drawn)| drawn).collect()
}

/// Стиль картинки и её место в нём.
fn shot(plan: &Plan, index: usize, slot: &Slot, scale: Scale) -> Result<(String, Shot), ArtError> {
    let sprite = plan.sprite(slot, scale)?;
    let class = format!("rf-i{index}");
    let style = format!(".{class}{{{}}}", declarations(slot, &sprite));
    let (width, height) = sprite.cell(0).dimensions();
    let shot = Shot {
        class,
        format: sprite.format,
        width: width as f32,
        height: height as f32,
        margins: sprite.margins,
    };
    Ok((style, shot))
}

/// Кадры, которые нужны окну: имя переменной CSS и номер.
fn frames(slot: &Slot) -> Vec<(&'static str, u32)> {
    match slot.format {
        Format::Button | Format::Row => vec![("normal", 0), ("hover", 1), ("pressed", 2)],
        Format::Knob => {
            let position = position(&slot.element);
            let last = (KNOB_FRAMES - 1) as f32;
            vec![("normal", (position * last).round() as u32)]
        }
        // Пары «погасшая — горящая»: обычный трек и трек с включённой записью.
        Format::Strip(_) => vec![("normal", 0), ("lit", 1), ("armed", 4), ("armed-lit", 5)],
        Format::Groove(_)
        | Format::Thumb(_)
        | Format::Clip(_)
        | Format::Backdrop
        | Format::Item
        | Format::Well
        | Format::Overlay
        | Format::Scrollbar => {
            vec![("normal", 0)]
        }
    }
}

/// Положение фейдера или ручки в примере.
pub(crate) fn position(element: &str) -> f32 {
    match element {
        "volume" => VOLUME_POSITION,
        // Ширина 100 % — крайнее правое положение.
        "width" => 1.0,
        _ => CENTER,
    }
}

fn declarations(slot: &Slot, sprite: &Sprite) -> String {
    let mut text = format!("--edge:{};", sides(sprite.margins, ""));
    let _ = write!(text, "--edge-width:{};", sides(sprite.margins, "px"));
    let overlay = sprite.overlay.as_ref();
    if let Some(overlay) = overlay {
        let _ = write!(text, "--around:{};", sides(overlay.extent, ""));
        let _ = write!(text, "--around-width:{};", sides(overlay.extent, "px"));
        let _ = write!(
            text,
            "--outset:-{}px -{}px -{}px -{}px;",
            overlay.extent.top, overlay.extent.right, overlay.extent.bottom, overlay.extent.left
        );
    }
    for (name, index) in frames(slot) {
        let _ = write!(text, "--{name}:{};", url(&png(&sprite.cell(index))));
        if let Some(overlay) = overlay {
            let _ = write!(text, "--{name}-around:{};", url(&png(&overlay.cell(index))));
        }
    }
    text
}

/// Четыре стороны в порядке CSS.
fn sides(margins: Margins, unit: &str) -> String {
    let Margins {
        left,
        top,
        right,
        bottom,
    } = margins;
    format!("{top}{unit} {right}{unit} {bottom}{unit} {left}{unit}")
}

fn url(png: &[u8]) -> String {
    format!("url(data:image/png;base64,{})", BASE64_STANDARD.encode(png))
}
