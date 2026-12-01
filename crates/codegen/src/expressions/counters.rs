//! Loop counters that are kept as integers.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use tsrs_checker::typed::{BinaryOp, Expr, ExprKind};

/// Is this a counter, perhaps plus or minus a whole literal?
fn counts(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Counter(_) => true,
        ExprKind::Binary {
            op: BinaryOp::Add | BinaryOp::Subtract,
            left,
            right,
        } => counts(left) && right.whole_literal().is_some(),
        _ => false,
    }
}

impl Generator {
    /// A counter read as the `number` it is in the source.
    pub(crate) fn counter_value(&mut self, name: &str) -> String {
        self.need(Need::Parens);
        format!("({} as f64)", rust_name(name))
    }

    /// A value for which `is_whole` holds, as an `i64`.
    pub(crate) fn integer(&mut self, expr: &Expr) -> String {
        if let Some(value) = expr.whole_literal() {
            return value.to_string();
        }
        match &expr.kind {
            ExprKind::Counter(name) => rust_name(name),
            ExprKind::Widen(inner) => format!("i64::from({})", self.expression(inner)),
            ExprKind::Binary { op, left, right } => {
                let sign = if *op == BinaryOp::Add { "+" } else { "-" };
                let (left, right) = (self.integer(left), self.integer(right));
                format!("{left} {sign} {right}")
            }
            _ => unreachable!("only whole values are computed as integers"),
        }
    }

    /// `i % 7` for a whole number and a whole number written out that is not
    /// zero: done on integers, with no check that either is whole.
    pub(crate) fn whole_remainder(&mut self, left: &Expr, right: &Expr) -> Option<String> {
        let by = right.whole_literal().filter(|by| *by != 0)?;
        if !left.is_whole() {
            return None;
        }
        self.need(Need::WholeRem);
        let left = self.integer(left);
        Some(format!("__whole_rem({left}, {by})"))
    }

    /// The position in `a[i]`: a counter needs no check that it is whole.
    pub(crate) fn index_text(&mut self, index: &Expr) -> String {
        if counts(index) {
            self.integer(index)
        } else {
            self.expression(index)
        }
    }

    /// A comparison of a counter with a whole value, done on integers.
    pub(crate) fn counter_comparison(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
    ) -> Option<String> {
        let sign = match op {
            BinaryOp::Equal => "==",
            BinaryOp::NotEqual => "!=",
            BinaryOp::Less => "<",
            BinaryOp::LessEqual => "<=",
            BinaryOp::Greater => ">",
            BinaryOp::GreaterEqual => ">=",
            _ => return None,
        };
        let integers = left.is_whole() && right.is_whole();
        if !integers || !(counts(left) || counts(right)) {
            return None;
        }
        let (left, right) = (self.integer(left), self.integer(right));
        Some(format!("{left} {sign} {right}"))
    }
}
