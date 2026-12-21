//! Расчёт разобранной программы.

use std::sync::Arc;

use crate::expr::{Atom, Expr, Operator, Scalar, Test};
use crate::names::{NameId, Names};
use crate::program::{Block, Statement};
use crate::{Coords, SLOTS};

/// Итоговые значения элементов и переменных.
#[derive(Clone, Debug)]
pub struct Output {
    names: Arc<Names>,
    values: Vec<Option<Coords>>,
}

impl Output {
    /// Значение элемента или переменной, если программа его задала.
    pub fn get(&self, name: &str) -> Option<Coords> {
        self.values[self.names.find(name)? as usize]
    }
}

pub(crate) struct Evaluator<'a> {
    /// Чем читаются имена, которые программа не задавала: окружение и параметры.
    outer: Vec<f32>,
    selected: Option<&'a str>,
    output: Output,
}

impl<'a> Evaluator<'a> {
    pub fn new(names: Arc<Names>, outer: Vec<f32>, selected: Option<&'a str>) -> Self {
        let count = names.len();
        Self {
            outer,
            selected,
            output: Output {
                names,
                values: vec![None; count],
            },
        }
    }

    pub fn run(mut self, root: &Block) -> Output {
        self.block(root);
        self.output
    }

    fn block(&mut self, block: &Block) {
        for statement in &block.statements {
            match statement {
                Statement::Set(target, expr) => {
                    self.output.values[*target as usize] = Some(self.expr(expr));
                }
                Statement::Clear(targets) => {
                    for target in targets {
                        self.output.values[*target as usize] = None;
                    }
                }
                // Вложенный макет наследует родителя, поэтому выполняется весь
                // путь до выбранного.
                Statement::Layout(inner) => {
                    if self.selected.is_some_and(|name| inner.leads_to(name)) {
                        self.block(&inner.block);
                    }
                }
            }
        }
    }

    fn expr(&self, expr: &Expr) -> Coords {
        match expr {
            Expr::Constant(value) => *value,
            Expr::Atom(atom) => self.atom(atom),
            Expr::List(atoms) => {
                let mut value = [0.0; SLOTS];
                for (slot, atom) in atoms.iter().enumerate() {
                    value[slot] = self.atom(atom)[slot];
                }
                value
            }
            Expr::Choice {
                left,
                test,
                right,
                branches,
            } => {
                if holds(self.scalar(left), *test, self.scalar(right)) {
                    self.expr(&branches.0)
                } else {
                    self.expr(&branches.1)
                }
            }
            Expr::Binary { operator, operands } => {
                let first = self.expr(&operands.0);
                let second = self.expr(&operands.1);
                self.combine(operator, first, second)
            }
        }
    }

    fn combine(&self, operator: &Operator, first: Coords, second: Coords) -> Coords {
        let by_slot = |f: &dyn Fn(f32, f32) -> f32| std::array::from_fn(|i| f(first[i], second[i]));
        match operator {
            Operator::Add => by_slot(&|a, b| a + b),
            Operator::Subtract => by_slot(&|a, b| a - b),
            Operator::Multiply => by_slot(&|a, b| a * b),
            Operator::Divide => by_slot(&|a, b| if b == 0.0 { 0.0 } else { a / b }),
            Operator::WeightedSum(x, y) => {
                let (x, y) = (self.scalar(x), self.scalar(y));
                by_slot(&|a, b| x * a + y * b)
            }
            Operator::ShiftedProduct(x, y) => {
                let (x, y) = (self.scalar(x), self.scalar(y));
                by_slot(&|a, b| (a + x) * (b + y))
            }
        }
    }

    fn atom(&self, atom: &Atom) -> Coords {
        match atom {
            Atom::Number(value) => [*value; SLOTS],
            Atom::Name(name) => self.name(*name),
            Atom::Component(name, index) => [self.name(*name)[*index]; SLOTS],
            Atom::Placed { source, slot } => {
                let mut value = [0.0; SLOTS];
                value[*slot] = self.scalar(source);
                value
            }
        }
    }

    fn scalar(&self, scalar: &Scalar) -> f32 {
        match scalar {
            Scalar::Number(value) => *value,
            Scalar::Component(name, index) => self.name(*name)[*index],
        }
    }

    fn name(&self, name: NameId) -> Coords {
        let index = name as usize;
        self.output.values[index].unwrap_or([self.outer[index]; SLOTS])
    }
}

fn holds(left: f32, test: Test, right: f32) -> bool {
    match test {
        Test::Less => left < right,
        Test::LessEqual => left <= right,
        Test::Greater => left > right,
        Test::GreaterEqual => left >= right,
        Test::Equal => left == right,
        Test::NotEqual => left != right,
        Test::AnyBit => (left as i64) & (right as i64) != 0,
    }
}
