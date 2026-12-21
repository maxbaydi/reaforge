//! Разобранный `rtconfig.txt`.

use std::collections::HashMap;
use std::sync::Arc;

use crate::builder::Builder;
use crate::env::Env;
use crate::eval::{Evaluator, Output};
use crate::expr::{Expr, number};
use crate::names::{NameId, Names};
use crate::{lexer, macros};

/// Параметр темы (`define_parameter`), который пользователь меняет в REAPER.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub description: String,
    pub default: f32,
    pub min: Option<f32>,
    pub max: Option<f32>,
}

/// Макет (`Layout`) и папка картинок, которой он пользуется.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub name: String,
    pub images: Option<String>,
}

/// Свой элемент темы (`custom`, REAPER 7).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomElement {
    pub label: String,
    pub command: String,
    pub description: String,
    pub image: Option<String>,
}

/// Ошибка в тексте программы. Разбор на ней не останавливается: в изданных
/// темах такие ошибки есть, и REAPER их пропускает.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: usize,
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

#[derive(Debug)]
pub(crate) enum Statement {
    Set(NameId, Expr),
    Clear(Vec<NameId>),
    Front(Vec<NameId>),
    Layout(LayoutBlock),
}

#[derive(Debug, Default)]
pub(crate) struct Block {
    pub statements: Vec<Statement>,
}

#[derive(Debug)]
pub(crate) struct LayoutBlock {
    /// Имя макета и имена всех вложенных в него.
    pub reachable: Vec<String>,
    pub block: Block,
}

impl LayoutBlock {
    pub fn leads_to(&self, name: &str) -> bool {
        self.reachable.iter().any(|known| known == name)
    }
}

/// `layout_dpi_translate`: какой макет взять вместо выбранного при масштабе.
#[derive(Debug)]
pub(crate) struct LayoutScaleRule {
    pub requested: String,
    pub above: f32,
    pub layout: String,
}

/// `misc_dpi_translate`: из какой папки брать картинки при масштабе.
#[derive(Debug)]
pub(crate) struct ImageScaleRule {
    pub above_percent: f32,
    pub folder: String,
}

/// Программа WALTER, готовая к многократному расчёту.
#[derive(Debug, Default)]
pub struct Program {
    pub(crate) names: Arc<Names>,
    pub(crate) root: Block,
    pub(crate) layouts: Vec<Layout>,
    pub(crate) params: Vec<Param>,
    pub(crate) customs: HashMap<String, CustomElement>,
    pub(crate) globals: HashMap<String, Vec<String>>,
    pub(crate) layout_scales: Vec<LayoutScaleRule>,
    pub(crate) image_scales: Vec<ImageScaleRule>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl Program {
    pub fn parse(source: &str) -> Self {
        let (lines, diagnostics) = macros::expand(lexer::lines(source));
        Builder::new(diagnostics).build(&lines)
    }

    /// Считает раскладку. `layout` — выбранный макет; `None` — макет по умолчанию.
    pub fn evaluate(&self, layout: Option<&str>, env: &Env) -> Output {
        let mut outer = vec![0.0; self.names.len()];
        let defaults = self
            .params
            .iter()
            .map(|param| (param.name.as_str(), param.default));
        for (name, value) in defaults.chain(env.iter()) {
            if let Some(id) = self.names.find(name) {
                outer[id as usize] = value;
            }
        }
        Evaluator::new(Arc::clone(&self.names), outer, layout).run(&self.root)
    }

    /// Все макеты, включая вложенные, в порядке появления.
    pub fn layouts(&self) -> &[Layout] {
        &self.layouts
    }

    pub fn params(&self) -> &[Param] {
        &self.params
    }

    pub fn custom(&self, element: &str) -> Option<&CustomElement> {
        self.customs.get(element)
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Общая настройка вне макетов: `mcp_min_height`, `*_zeroline` и другие.
    pub fn global(&self, name: &str) -> Option<&[String]> {
        self.globals
            .get(&name.to_ascii_lowercase())
            .map(Vec::as_slice)
    }

    pub fn global_number(&self, name: &str) -> Option<f32> {
        number(self.global(name)?.first()?)
    }

    /// Папка картинок для масштаба (1.0 = 100 %), если нужна не основная.
    pub fn image_folder_for_scale(&self, scale: f32) -> Option<&str> {
        self.image_scales
            .iter()
            .filter(|rule| scale * 100.0 > rule.above_percent)
            .max_by(|a, b| a.above_percent.total_cmp(&b.above_percent))
            .map(|rule| rule.folder.as_str())
    }

    /// Макет, которым REAPER заменит `requested` при масштабе. Пустое имя —
    /// макет по умолчанию.
    pub fn layout_for_scale(&self, requested: &str, scale: f32) -> Option<&str> {
        self.layout_scales
            .iter()
            .filter(|rule| rule.requested == requested && scale > rule.above)
            .max_by(|a, b| a.above.total_cmp(&b.above))
            .map(|rule| rule.layout.as_str())
    }
}
