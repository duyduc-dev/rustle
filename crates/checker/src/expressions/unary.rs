//! `-`, `!` and `~`.

use crate::expressions::fits_i32;
use crate::expressions::is_numeric;
use crate::expressions::literal;
use crate::expressions::number_literal;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Type, UnaryOp};

impl Checker {
    pub(crate) fn unary(
        &mut self,
        expr: &ast::Expr,
        op: UnaryOp,
        operand: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        // `-2147483648` fits in an `i32` although `2147483648` does not.
        if let Some(value) = literal(expr)
            && expected == Some(&Type::I32)
            && fits_i32(value)
        {
            return Some(number_literal(value, expected));
        }
        let hint = match op {
            UnaryOp::Negate => expected,
            UnaryOp::Not | UnaryOp::BitNot => None,
        };
        let checked = self.value(operand, hint)?;
        let (accepted, symbol, needs) = match op {
            UnaryOp::Negate => (is_numeric(&checked.ty), "-", "a number"),
            UnaryOp::Not => (checked.ty == Type::Boolean, "!", "a `boolean`"),
            UnaryOp::BitNot => (is_numeric(&checked.ty), "~", "a number"),
        };
        if !accepted {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("operator `{symbol}` needs {needs}, found `{found}`"),
            );
        }
        // The bits of a number make an `i32`.
        let ty = match op {
            UnaryOp::BitNot => Type::I32,
            _ => checked.ty.clone(),
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Unary {
                op,
                operand: Box::new(checked),
            },
        })
    }
}
