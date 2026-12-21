//! Раскрытие `macro … endmacro` и `def`: обе команды — подстановка токенов.

use std::collections::HashMap;

use crate::lexer::{Line, Token};
use crate::program::Diagnostic;

/// Глубже этого вложенность означает макрос, который вызывает сам себя.
const MAX_DEPTH: usize = 32;

/// Склейка имён внутри макроса: `master.##dest`.
const JOIN: &str = "##";

struct Macro {
    params: Vec<String>,
    body: Vec<Line>,
}

#[derive(Default)]
struct Expander {
    macros: HashMap<String, Macro>,
    defs: HashMap<String, Vec<Token>>,
    output: Vec<Line>,
    diagnostics: Vec<Diagnostic>,
}

/// Программа без макросов и `def`, в порядке выполнения.
pub(crate) fn expand(lines: Vec<Line>) -> (Vec<Line>, Vec<Diagnostic>) {
    let mut expander = Expander::default();
    let mut rest = lines.into_iter();
    while let Some(line) = rest.next() {
        if line.command() != "macro" {
            expander.emit(line, 0);
            continue;
        }
        let mut body = Vec::new();
        let mut closed = false;
        for inner in rest.by_ref() {
            if inner.command() == "endmacro" {
                closed = true;
                break;
            }
            body.push(inner);
        }
        if !closed {
            expander
                .diagnostics
                .push(Diagnostic::new(line.number, "macro без endmacro"));
        }
        let mut names = line.args().iter().map(|token| token.text.clone());
        if let Some(name) = names.next() {
            let params = names.collect();
            expander.macros.insert(name, Macro { params, body });
        }
    }
    (expander.output, expander.diagnostics)
}

impl Expander {
    fn emit(&mut self, mut line: Line, depth: usize) {
        if line.command() == "def" {
            if let [name, value @ ..] = line.args() {
                let value = self.replace_defs(value);
                self.defs.insert(name.text.clone(), value);
            }
            return;
        }
        let called = line
            .tokens
            .first()
            .and_then(|head| self.macros.get(&head.text));
        let Some(called) = called else {
            if !self.defs.is_empty() {
                line.tokens = self.replace_defs(&line.tokens);
            }
            self.output.push(line);
            return;
        };
        if depth == MAX_DEPTH {
            let message = format!("макрос {} вызывает сам себя", line.tokens[0].text);
            self.diagnostics.push(Diagnostic::new(line.number, message));
            return;
        }
        let expanded: Vec<Line> = called
            .body
            .iter()
            .map(|inner| called.fill(inner, line.args()))
            .collect();
        for inner in expanded {
            self.emit(inner, depth + 1);
        }
    }

    fn replace_defs(&self, tokens: &[Token]) -> Vec<Token> {
        let mut result = Vec::with_capacity(tokens.len());
        for token in tokens {
            match self.defs.get(&token.text) {
                Some(value) if !token.quoted => result.extend_from_slice(value),
                _ => result.push(token.clone()),
            }
        }
        result
    }
}

impl Macro {
    /// Строка тела с подставленными аргументами вызова. Пропущенный аргумент
    /// остаётся на своём месте пустым и читается как ноль.
    fn fill(&self, line: &Line, args: &[Token]) -> Line {
        let fill_token = |token: &Token| match self.param_index(&token.text) {
            Some(index) => args.get(index).cloned().unwrap_or(Token::bare("")),
            None => Token {
                text: token
                    .text
                    .split(JOIN)
                    .map(|part| self.fill_words(part, args))
                    .collect(),
                quoted: token.quoted,
            },
        };
        Line {
            number: line.number,
            tokens: line.tokens.iter().map(fill_token).collect(),
        }
    }

    /// Замена параметров, которые стоят в тексте отдельным словом: `form{0}==1`.
    fn fill_words(&self, text: &str, args: &[Token]) -> String {
        let mut result = String::with_capacity(text.len());
        let mut rest = text;
        while !rest.is_empty() {
            let word_end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
            let (word, tail) = rest.split_at(word_end);
            match self.param_index(word) {
                Some(index) => result.push_str(args.get(index).map_or("", |arg| &arg.text)),
                None => result.push_str(word),
            }
            let gap_end = tail.find(is_word).unwrap_or(tail.len());
            let (gap, next) = tail.split_at(gap_end);
            result.push_str(gap);
            rest = next;
        }
        result
    }

    fn param_index(&self, text: &str) -> Option<usize> {
        self.params.iter().position(|param| param == text)
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
