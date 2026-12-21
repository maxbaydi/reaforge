//! Выражения `set`: разбор префиксной записи в дерево.

use crate::lexer::Token;
use crate::names::{NameId, Names};
use crate::{Coords, SLOTS};

const SLOT_NAMES: [&str; SLOTS] = ["x", "y", "w", "h", "ls", "ts", "rs", "bs"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Atom {
    Number(f32),
    /// Имя целиком; в списке `[…]` берётся компонент по месту.
    Name(NameId),
    /// `name{i}` — один компонент, повторённый во всех местах.
    Component(NameId, usize),
    /// `value@i` — значение только в одном месте, остальные нули.
    Placed {
        source: Scalar,
        slot: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Scalar {
    Number(f32),
    Component(NameId, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Test {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
    AnyBit,
}

/// Длинные операторы раньше коротких: иначе `<=` прочитается как `<`.
const COMPARISONS: [(&str, Test); 6] = [
    ("<=", Test::LessEqual),
    (">=", Test::GreaterEqual),
    ("==", Test::Equal),
    ("!=", Test::NotEqual),
    ("<", Test::Less),
    (">", Test::Greater),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    /// `+:a:b` — a·первое + b·второе.
    WeightedSum(Scalar, Scalar),
    /// `*:a:b` — (первое + a)·(второе + b).
    ShiftedProduct(Scalar, Scalar),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expr {
    Atom(Atom),
    Constant(Coords),
    List(Vec<Atom>),
    Choice {
        left: Scalar,
        test: Test,
        right: Scalar,
        branches: Box<(Expr, Expr)>,
    },
    Binary {
        operator: Operator,
        operands: Box<(Expr, Expr)>,
    },
}

pub(crate) struct Parser<'a> {
    names: &'a mut Names,
    tokens: &'a [Token],
    position: usize,
    /// Имя, которое задаётся: его прежнее значение дают `.` и пропущенная ветка.
    target: NameId,
}

impl<'a> Parser<'a> {
    pub fn new(names: &'a mut Names, target: NameId, tokens: &'a [Token]) -> Self {
        Self {
            names,
            tokens,
            position: 0,
            target,
        }
    }

    pub fn parse(&mut self) -> Expr {
        let Some(token) = self.tokens.get(self.position) else {
            return self.current();
        };
        self.position += 1;
        let text = token.text.as_str();
        if text == "[" {
            return self.list();
        }
        if text == "]" {
            // Лишняя скобка обрывает выражение, значение остаётся прежним.
            self.position = self.tokens.len();
            return self.current();
        }
        if let Some((left, test, right)) = self.condition(text) {
            let branches = Box::new((self.parse(), self.parse()));
            return Expr::Choice {
                left,
                test,
                right,
                branches,
            };
        }
        if let Some(operator) = self.operator(text) {
            let operands = Box::new((self.parse(), self.parse()));
            return Expr::Binary { operator, operands };
        }
        Expr::Atom(self.atom(text))
    }

    /// Остались ли токены после полного выражения.
    pub fn leftover(&self) -> bool {
        self.position < self.tokens.len()
    }

    fn current(&self) -> Expr {
        Expr::Atom(Atom::Name(self.target))
    }

    fn list(&mut self) -> Expr {
        let mut atoms = Vec::with_capacity(SLOTS);
        while let Some(token) = self.tokens.get(self.position) {
            self.position += 1;
            if token.text == "]" {
                break;
            }
            let atom = self.atom(&token.text);
            if atoms.len() < SLOTS {
                atoms.push(atom);
            }
        }
        let mut constant = [0.0; SLOTS];
        for (slot, atom) in constant.iter_mut().zip(&atoms) {
            let Atom::Number(value) = atom else {
                return Expr::List(atoms);
            };
            *slot = *value;
        }
        Expr::Constant(constant)
    }

    fn condition(&mut self, text: &str) -> Option<(Scalar, Test, Scalar)> {
        if let Some(name) = text.strip_prefix('?') {
            return Some((self.scalar(name), Test::NotEqual, Scalar::Number(0.0)));
        }
        let compared = COMPARISONS.iter().find_map(|(sign, test)| {
            let (left, right) = text.split_once(sign)?;
            (!left.is_empty() && !right.is_empty()).then_some((left, *test, right))
        });
        if let Some((left, test, right)) = compared {
            return Some((self.scalar(left), test, self.scalar(right)));
        }
        if let Some(name) = text.strip_prefix('!') {
            return Some((self.scalar(name), Test::Equal, Scalar::Number(0.0)));
        }
        let (left, right) = text.split_once('&')?;
        (!left.is_empty() && !right.is_empty()).then(|| {
            let left = self.scalar(left);
            (left, Test::AnyBit, self.scalar(right))
        })
    }

    fn operator(&mut self, text: &str) -> Option<Operator> {
        match text {
            "+" => return Some(Operator::Add),
            "-" => return Some(Operator::Subtract),
            "*" => return Some(Operator::Multiply),
            "/" => return Some(Operator::Divide),
            _ => {}
        }
        let sum = text.strip_prefix("+:");
        let factors = sum.or_else(|| text.strip_prefix("*:"))?;
        let (first, second) = factors.split_once(':').unwrap_or((factors, "0"));
        let (first, second) = (self.scalar(first), self.scalar(second));
        Some(match sum {
            Some(_) => Operator::WeightedSum(first, second),
            None => Operator::ShiftedProduct(first, second),
        })
    }

    fn atom(&mut self, text: &str) -> Atom {
        if let Some((value, slot)) = text.rsplit_once('@') {
            let slot = slot_index(slot);
            let source = match self.atom(value) {
                Atom::Number(number) => Scalar::Number(number),
                Atom::Name(name) => Scalar::Component(name, slot),
                Atom::Component(name, index) => Scalar::Component(name, index),
                Atom::Placed { source, .. } => source,
            };
            return Atom::Placed { source, slot };
        }
        if let Some((name, index)) = text.split_once('{') {
            if let Some(value) = number(name) {
                return Atom::Number(value);
            }
            let index = index.split('}').next().map_or(0, slot_index);
            return Atom::Component(self.name(name), index);
        }
        match number(text) {
            Some(value) => Atom::Number(value),
            None => Atom::Name(self.name(text)),
        }
    }

    fn name(&mut self, text: &str) -> NameId {
        match text {
            "." => self.target,
            _ => self.names.intern(text),
        }
    }

    fn scalar(&mut self, text: &str) -> Scalar {
        match self.atom(text) {
            Atom::Number(value) => Scalar::Number(value),
            Atom::Name(name) => Scalar::Component(name, 0),
            Atom::Component(name, index) => Scalar::Component(name, index),
            Atom::Placed { source, slot: 0 } => source,
            Atom::Placed { .. } => Scalar::Number(0.0),
        }
    }
}

/// Число WALTER. `inf` и `nan` для языка — обычные имена.
pub(crate) fn number(text: &str) -> Option<f32> {
    let numeric = text
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'));
    if numeric { text.parse().ok() } else { None }
}

/// Номер места: `x`…`bs` или число. Неизвестное место читается как первое.
fn slot_index(text: &str) -> usize {
    SLOT_NAMES
        .iter()
        .position(|name| *name == text)
        .or_else(|| text.parse().ok().filter(|index| *index < SLOTS))
        .unwrap_or(0)
}
