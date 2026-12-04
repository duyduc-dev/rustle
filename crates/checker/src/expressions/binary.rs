//! Binary operators: which questions come first, and what the result is.

use crate::conversions::nothing_written;
use crate::conversions::{as_element, is_ambiguous, is_element, nothing_of, to_number};
use crate::expressions::{as_text, concat, has_text, is_numeric};
use crate::narrow::kind_test;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Pos, Type};

impl Checker {
    pub(crate) fn binary(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        use BinaryOp::*;
        if matches!(op, Equal | NotEqual)
            && let Some((object, field, tag, boolean)) = kind_test(left, right)
            && let Some(result) = self.kind_comparison(pos, op, object, (field, boolean), &tag)
        {
            return result;
        }
        if matches!(op, Equal | NotEqual)
            && (nothing_written(left).is_some()
                || nothing_written(right).is_some()
                || matches!(right.kind, ExprKind::NullOrUndefined))
        {
            return self.null_comparison(pos, op, left, right);
        }
        if op == Or {
            return self.or_value(pos, left, right, expected);
        }
        let (left, right) = self.operands_of(op, left, right, expected);
        self.apply_operator(pos, op, left?, right?)
    }

    /// If one of two objects is a class that implements the interface the other
    /// is, makes both the interface.
    fn as_wider_object(&self, left: typed::Expr, right: typed::Expr) -> (typed::Expr, typed::Expr) {
        let (Type::Object(a), Type::Object(b)) = (&left.ty, &right.ty) else {
            return (left, right);
        };
        let implements = |class: &String, interface: &String| {
            class != interface
                && self
                    .types
                    .get(class)
                    .is_some_and(|info| info.implements.contains(interface))
        };
        let up = |value: typed::Expr, target: &Type| typed::Expr {
            ty: target.clone(),
            kind: typed::ExprKind::Upcast(Box::new(value)),
        };
        if implements(a, b) {
            let target = right.ty.clone();
            (up(left, &target), right)
        } else if implements(b, a) {
            let target = left.ty.clone();
            (left, up(right, &target))
        } else {
            (left, right)
        }
    }

    /// The operator applied to two checked values.
    fn apply_operator(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: typed::Expr,
        right: typed::Expr,
    ) -> Option<typed::Expr> {
        use BinaryOp::*;
        // Dates are compared by their time, as in JavaScript (`valueOf`).
        let (left, right) = if matches!(op, Less | LessEqual | Greater | GreaterEqual)
            && left.ty == Type::Date
            && right.ty == Type::Date
        {
            let time = |date: typed::Expr| typed::Expr {
                ty: Type::Number,
                kind: typed::ExprKind::DateGet {
                    date: Box::new(date),
                    name: "getTime".to_string(),
                    args: Vec::new(),
                },
            };
            (time(left), time(right))
        } else {
            (left, right)
        };
        // Members of an enum are numbers or texts, as in JavaScript.
        let (mut left, mut right) =
            if matches!(left.ty, Type::Enum(_)) || matches!(right.ty, Type::Enum(_)) {
                self.enum_operands(pos, op, left, right)?
            } else {
                (left, right)
            };
        // An input compared with any element is compared as an element.
        if matches!(op, Equal | NotEqual) && is_element(&left.ty) && is_element(&right.ty) {
            left = as_element(left);
            right = as_element(right);
        }
        // A class and an interface it implements compare as the interface.
        if matches!(op, Equal | NotEqual) {
            (left, right) = self.as_wider_object(left, right);
        }
        // A function written by name is made anew whenever it is used as a value,
        // so it would never be the same as itself.
        if matches!(op, Equal | NotEqual)
            && [&left, &right]
                .iter()
                .any(|side| matches!(side.kind, typed::ExprKind::FunctionRef(_)))
        {
            let message = "a function declared with `function` cannot be compared: it is not \
                           one value";
            return self.fail_with_help(
                pos,
                message,
                "keep it in a variable first: `const f = name;`",
            );
        }
        let (a, b) = (left.ty.clone(), right.ty.clone());

        let either_nullable = matches!(a, Type::Nullable(..)) || matches!(b, Type::Nullable(..));
        if matches!(op, Equal | NotEqual) && either_nullable {
            let unclear = |one: &typed::Expr, other: &typed::Expr| {
                is_ambiguous(one) && nothing_of(&other.ty).is_some()
            };
            if unclear(&left, &right) || unclear(&right, &left) {
                let message = "one side may be `null` or `undefined`, so the other must be \
                               neither";
                return self.fail_with_help(pos, message, "give it a fallback with `??` first");
            }
            return self.nullable_comparison(pos, op, left, right);
        }

        // `+` with a string on either side joins text, and an object with a
        // `toString` is text.
        let (left, right, a, b) = if op == Add && (a == Type::String || b == Type::String) {
            let left = self.with_to_string(pos, left)?;
            let right = self.with_to_string(pos, right)?;
            let left = self.list_as_text(pos, left)?;
            let right = self.list_as_text(pos, right)?;
            let (a, b) = (left.ty.clone(), right.ty.clone());
            (left, right, a, b)
        } else {
            (left, right, a, b)
        };
        if op == Add && (a == Type::String || b == Type::String) {
            for ty in [&a, &b] {
                if !has_text(ty) {
                    return self.no_text(pos, ty);
                }
            }
            return Some(concat(vec![as_text(left), as_text(right)]));
        }

        self.check_operand_types(pos, op, &a, &b)?;
        Some(operation(op, left, right))
    }
}

/// `left op right`, for types already found to suit the operator.
fn operation(op: BinaryOp, left: typed::Expr, right: typed::Expr) -> typed::Expr {
    use BinaryOp::*;
    // Two `i32` values stay `i32`. A mix becomes two `number`s, and so does
    // anything divided. Values that are not numbers are left alone.
    let numbers = is_numeric(&left.ty) && is_numeric(&right.ty);
    // A bitwise operator takes the bits of each side as it is.
    let keep = !numbers || op.is_bitwise() || (left.ty == right.ty && op != Divide);
    let (left, right) = if keep {
        (left, right)
    } else {
        (to_number(left), to_number(right))
    };
    let ty = match op {
        Add | Subtract | Multiply | Remainder => left.ty.clone(),
        Divide => Type::Number,
        Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual | And | Or => Type::Boolean,
        // Its result may be above the largest `i32`.
        ShiftRightUnsigned => Type::Number,
        BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight => Type::I32,
    };
    typed::Expr {
        ty,
        kind: typed::ExprKind::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        },
    }
}
