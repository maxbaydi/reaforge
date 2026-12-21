//! Сборка [`Program`] из строк с раскрытыми макросами.

use std::sync::Arc;

use crate::expr::{Parser, number};
use crate::lexer::{Line, Token};
use crate::names::Names;
use crate::program::{
    Block, CustomElement, Diagnostic, ImageScaleRule, Layout, LayoutBlock, LayoutScaleRule, Param,
    Program, Statement,
};

/// Открытый макет: номер строки, имя и уже собранные команды.
struct OpenLayout {
    line: usize,
    name: String,
    nested: Vec<String>,
    block: Block,
}

pub(crate) struct Builder {
    names: Names,
    program: Program,
    root: Block,
    open: Vec<OpenLayout>,
}

impl Builder {
    pub fn new(diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            names: Names::default(),
            program: Program {
                diagnostics,
                ..Program::default()
            },
            root: Block::default(),
            open: Vec::new(),
        }
    }

    pub fn build(mut self, lines: &[Line]) -> Program {
        // Маска `clear tcp.*` действует на все имена программы, поэтому сначала
        // собираются имена, а команды — вторым проходом.
        for line in lines.iter().filter(|line| line.command() == "set") {
            if let Some(target) = line.args().first() {
                self.names.intern(&target.text);
            }
        }
        for line in lines {
            self.line(line);
        }
        while let Some(layout) = self.open.last() {
            let message = format!("Layout \"{}\" без EndLayout", layout.name);
            self.report(layout.line, message);
            self.close_layout();
        }
        self.program.names = Arc::new(self.names);
        self.program.root = self.root;
        self.program
    }

    fn line(&mut self, line: &Line) {
        let args = line.args();
        let command = line.command();
        match command.as_str() {
            "set" => self.set(line.number, args),
            // Значений темы по умолчанию здесь нет, поэтому сброс — это очистка.
            "clear" | "reset" => self.clear(args),
            "front" => {
                let targets = args
                    .iter()
                    .map(|token| self.names.intern(&token.text))
                    .collect();
                self.push(Statement::Front(targets));
            }
            "custom" => self.custom(args),
            "layout" => self.open_layout(line.number, args),
            "endlayout" if self.open.is_empty() => {
                self.report(line.number, "EndLayout без Layout");
            }
            "endlayout" => self.close_layout(),
            "define_parameter" => self.program.params.extend(parameter(args)),
            "layout_dpi_translate" => self.program.layout_scales.extend(layout_scale(args)),
            "misc_dpi_translate" => self.program.image_scales.extend(image_scale(args)),
            "" => {}
            _ if self.open.is_empty() => {
                let values = args.iter().map(|token| token.text.clone()).collect();
                self.program.globals.entry(command).or_insert(values);
            }
            _ => {}
        }
    }

    fn set(&mut self, line: usize, args: &[Token]) {
        let [target, value @ ..] = args else {
            self.report(line, "set без имени");
            return;
        };
        let target = self.names.intern(&target.text);
        let mut parser = Parser::new(&mut self.names, target, value);
        let expr = parser.parse();
        if parser.leftover() {
            self.report(line, "лишние значения после выражения");
        }
        self.push(Statement::Set(target, expr));
    }

    fn clear(&mut self, args: &[Token]) {
        let mut targets = Vec::new();
        for token in args {
            match token.text.strip_suffix('*') {
                Some(prefix) => targets.extend(self.names.with_prefix(prefix)),
                None => targets.push(self.names.intern(&token.text)),
            }
        }
        self.push(Statement::Clear(targets));
    }

    fn custom(&mut self, args: &[Token]) {
        let mut texts = args.iter().map(|token| token.text.clone());
        let Some(name) = texts.next() else { return };
        let element = CustomElement {
            label: texts.next().unwrap_or_default(),
            command: texts.next().unwrap_or_default(),
            description: texts.next().unwrap_or_default(),
            image: texts.next().filter(|image| !image.is_empty()),
        };
        self.program.customs.insert(name, element);
    }

    fn open_layout(&mut self, line: usize, args: &[Token]) {
        let text = |index: usize| args.get(index).map(|token| token.text.clone());
        let name = text(0).unwrap_or_default();
        if !self.program.layouts.iter().any(|known| known.name == name) {
            self.program.layouts.push(Layout {
                name: name.clone(),
                images: text(1).filter(|folder| !folder.is_empty()),
            });
        }
        self.open.push(OpenLayout {
            line,
            name,
            nested: Vec::new(),
            block: Block::default(),
        });
    }

    fn close_layout(&mut self) {
        let Some(layout) = self.open.pop() else {
            return;
        };
        let mut reachable = layout.nested;
        reachable.push(layout.name);
        if let Some(parent) = self.open.last_mut() {
            parent.nested.extend_from_slice(&reachable);
        }
        self.push(Statement::Layout(LayoutBlock {
            reachable,
            block: layout.block,
        }));
    }

    fn push(&mut self, statement: Statement) {
        let block = match self.open.last_mut() {
            Some(layout) => &mut layout.block,
            None => &mut self.root,
        };
        block.statements.push(statement);
    }

    fn report(&mut self, line: usize, message: impl Into<String>) {
        self.program
            .diagnostics
            .push(Diagnostic::new(line, message));
    }
}

fn parameter(args: &[Token]) -> Option<Param> {
    let value = |index: usize| args.get(index).and_then(|token| number(&token.text));
    Some(Param {
        name: args.first()?.text.clone(),
        description: args.get(1)?.text.clone(),
        default: value(2)?,
        min: value(3),
        max: value(4),
    })
}

fn layout_scale(args: &[Token]) -> Option<LayoutScaleRule> {
    let [requested, above, layout, ..] = args else {
        return None;
    };
    Some(LayoutScaleRule {
        requested: requested.text.clone(),
        above: number(&above.text)?,
        layout: layout.text.clone(),
    })
}

fn image_scale(args: &[Token]) -> Option<ImageScaleRule> {
    let [above, folder, ..] = args else {
        return None;
    };
    Some(ImageScaleRule {
        above_percent: number(&above.text)?,
        folder: folder.text.clone(),
    })
}
