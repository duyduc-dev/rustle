//! `-`, `!` and the operators between two values.

use crate::expressions::{
    COMPARISON, UNARY, binary_precedence, is_nonzero_literal, literal_text, precedence, symbol,
};
use crate::generator::Generator;
use crate::needs::Need;
use crate::types::{is_function, is_object};
use tsrs_checker::typed::{BinaryOp, Expr, Type, UnaryOp};

impl Generator {
    pub(crate) fn unary_text(&mut self, op: UnaryOp, operand: &Expr) -> String {
        let operator = match op {
            UnaryOp::Negate => "-",
            UnaryOp::Not => "!",
            // Rust writes `~` as `!` on whole numbers.
            UnaryOp::BitNot if operand.ty == Type::Number => {
                return format!("!{}", self.bits(operand, false));
            }
            UnaryOp::BitNot => "!",
        };
        // `-(-x)` rather than `--x`.
        let parens = precedence(operand) <= UNARY;
        format!("{operator}{}", self.wrap(operand, parens))
    }

    pub(crate) fn binary_text(&mut self, op: BinaryOp, left: &Expr, right: &Expr) -> String {
        if op.is_bitwise() {
            return self.bitwise_text(op, left, right);
        }
        let equality = matches!(op, BinaryOp::Equal | BinaryOp::NotEqual);
        if equality && (is_object(&left.ty) || is_function(&left.ty)) {
            return self.identity_text(op, left, right);
        }
        if op == BinaryOp::Divide && !is_nonzero_literal(left) && !is_nonzero_literal(right) {
            self.need(Need::Div);
            let left = self.expression(left);
            return format!("__div({left}, {})", self.expression(right));
        }
        if op == BinaryOp::Remainder
            && left.ty == Type::Number
            && let Some(text) = self.whole_remainder(left, right)
        {
            return text;
        }
        if op == BinaryOp::Remainder && left.ty == Type::Number {
            self.need(Need::Rem);
            let left = self.expression(left);
            return format!("__rem({left}, {})", self.expression(right));
        }
        if equality && literal_text(left).is_some() != literal_text(right).is_some() {
            return self.literal_equality(op, left, right);
        }
        self.operator_text(op, left, right)
    }

    /// Objects are equal only if they are the very same one.
    fn identity_text(&mut self, op: BinaryOp, left: &Expr, right: &Expr) -> String {
        self.need(Need::Rc);
        let compare = if matches!(left.ty, Type::Nullable(..)) {
            self.need(Need::Same);
            "__same"
        } else {
            "Rc::ptr_eq"
        };
        let not = if op == BinaryOp::NotEqual { "!" } else { "" };
        let left = self.reference(left);
        format!("{not}{compare}({left}, {})", self.reference(right))
    }

    /// `s == "a"` compares directly, without building a `Str` for "a".
    /// Equality is symmetric, so the literal can always go last.
    fn literal_equality(&mut self, op: BinaryOp, left: &Expr, right: &Expr) -> String {
        let (value, text) = match literal_text(right) {
            Some(text) => (left, text),
            None => (right, literal_text(left).expect("one side is a literal")),
        };
        format!("{} {} {text:?}", self.comparand(value), symbol(op))
    }

    /// An operator written between its two sides.
    fn operator_text(&mut self, op: BinaryOp, left: &Expr, right: &Expr) -> String {
        let own = binary_precedence(op);
        // Rust rejects chains like `a < b == c` without parentheses.
        let left_parens = precedence(left) < own || (own == COMPARISON && precedence(left) == own);
        // Operators group from the left, so an equal one on the right needs
        // parentheses: `a - (b - c)`.
        let right_parens = precedence(right) <= own;
        // Comparing two strings or elements only reads them.
        let (left, right) = if matches!(
            left.ty,
            Type::String | Type::Text(_) | Type::Element | Type::Input | Type::Date
        ) {
            (self.comparand(left), self.comparand(right))
        } else {
            (self.wrap(left, left_parens), self.wrap(right, right_parens))
        };
        format!("{left} {} {right}", symbol(op))
    }
}
