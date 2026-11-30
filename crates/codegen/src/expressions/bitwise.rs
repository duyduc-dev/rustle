//! `& | ^ << >> >>>`, which work on 32 bits.

use crate::expressions::{ATOM, binary_precedence, precedence, symbol};
use crate::generator::Generator;
use crate::math_helpers::{INT32, SHIFT_LEFT, SHIFT_RIGHT, SHIFT_RIGHT_UNSIGNED};
use tsrs_checker::typed::{BinaryOp, Expr, Type};

impl Generator {
    pub(crate) fn bitwise_text(&mut self, op: BinaryOp, left: &Expr, right: &Expr) -> String {
        let shift = match op {
            BinaryOp::ShiftLeft => Some((SHIFT_LEFT, "__shl")),
            BinaryOp::ShiftRight => Some((SHIFT_RIGHT, "__shr")),
            BinaryOp::ShiftRightUnsigned => Some((SHIFT_RIGHT_UNSIGNED, "__ushr")),
            _ => None,
        };
        // Rust stops on a shift of 32 or more, where JS counts modulo 32.
        if let Some((helper, name)) = shift {
            self.math_helpers.insert(helper);
            let left = self.bits(left, false);
            let right = self.bits(right, false);
            return format!("{name}({left}, {right})");
        }
        let own = binary_precedence(op);
        let parens = |side: &Expr, limit: u8| {
            // A converted side is a call, which needs none.
            side.ty == Type::I32 && precedence(side) < limit
        };
        let left = self.bits(left, parens(left, own));
        // Operators group from the left, so an equal one on the right needs
        // parentheses.
        let right = self.bits(right, parens(right, (own + 1).min(ATOM)));
        format!("{left} {} {right}", symbol(op))
    }

    /// A number as the 32 bits JS works on.
    pub(crate) fn bits(&mut self, value: &Expr, parens: bool) -> String {
        if value.ty == Type::Number {
            self.math_helpers.insert(INT32);
            return format!("__int32({})", self.whole(value));
        }
        self.wrap(value, parens)
    }
}
