//! Binary operators.

use crate::conversions::CHECK_FIRST;
use crate::conversions::as_element;
use crate::conversions::converted;
use crate::conversions::is_element;
use crate::conversions::to_number;
use crate::expressions::as_text;
use crate::expressions::concat;
use crate::expressions::has_text;
use crate::expressions::is_constant;
use crate::narrow::both;
use crate::narrow::kind_test;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Pos, Type};

/// `current op value`, for a narrowed `current`, as a value of the variable's
/// declared type.
pub(crate) fn updated(
    current: typed::Expr,
    declared: &Type,
    op: ast::AssignOp,
    value: typed::Expr,
) -> typed::Expr {
    let ty = current.ty.clone();
    let kind = if ty == Type::String {
        typed::ExprKind::Concat(vec![current, value])
    } else {
        let op = match op {
            ast::AssignOp::Subtract => BinaryOp::Subtract,
            ast::AssignOp::Multiply => BinaryOp::Multiply,
            ast::AssignOp::Divide => BinaryOp::Divide,
            ast::AssignOp::Remainder => BinaryOp::Remainder,
            ast::AssignOp::Add | ast::AssignOp::Set => BinaryOp::Add,
        };
        typed::ExprKind::Binary {
            op,
            left: Box::new(current),
            right: Box::new(value),
        }
    };
    converted(typed::Expr { ty, kind }, declared)
}

pub(crate) fn is_numeric(ty: &Type) -> bool {
    matches!(ty, Type::Number | Type::I32)
}

pub(crate) fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        BinaryOp::Equal => "===",
        BinaryOp::NotEqual => "!==",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
    }
}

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
            && let Some((object, tag)) = kind_test(left, right)
            && let Some(result) = self.kind_comparison(pos, op, object, &tag)
        {
            return result;
        }
        if matches!(op, Equal | NotEqual)
            && (matches!(left.kind, ExprKind::Null) || matches!(right.kind, ExprKind::Null))
        {
            return self.null_comparison(pos, op, left, right);
        }
        // Only the result of `+ - * %` has the type of its operands.
        let hint = match op {
            Add | Subtract | Multiply | Remainder => expected,
            _ => None,
        };
        let (left, right) = if op == Divide {
            // Both sides become `number` anyway, so a literal must not adapt to
            // an `i32` neighbor: that would lose the sign of `-0`.
            (self.value(left, None), self.value(right, None))
        } else if matches!(op, And | Or) {
            // The right side runs only when the left side allows it, so it may
            // rely on what that proves.
            let facts = self.facts(left);
            let checked_left = self.value(left, None);
            let before = self.narrowed.clone();
            let proved = if op == And {
                facts.when_true
            } else {
                facts.when_false
            };
            self.narrowed = both(&before, &proved);
            let checked_right = self.value(right, None);
            self.narrowed = before;
            (checked_left, checked_right)
        } else {
            self.operands(left, right, hint)
        };
        let (mut left, mut right) = (left?, right?);
        // An input compared with any element is compared as an element.
        if matches!(op, Equal | NotEqual) && is_element(&left.ty) && is_element(&right.ty) {
            left = as_element(left);
            right = as_element(right);
        }
        let (a, b) = (left.ty.clone(), right.ty.clone());

        let either_nullable = matches!(a, Type::Nullable(_)) || matches!(b, Type::Nullable(_));
        if matches!(op, Equal | NotEqual) && either_nullable {
            return self.nullable_comparison(pos, op, left, right);
        }

        // `+` with a string on either side joins text.
        if op == Add && (a == Type::String || b == Type::String) {
            for ty in [&a, &b] {
                if !has_text(ty) {
                    return self.no_text(pos, ty);
                }
            }
            return Some(concat(vec![as_text(left), as_text(right)]));
        }

        let both_string = a == Type::String && b == Type::String;
        let both_boolean = a == Type::Boolean && b == Type::Boolean;
        // Objects and elements compare by identity, as in JS.
        let same_object = a == b && matches!(a, Type::Object(_) | Type::Element | Type::Input);
        let both_numeric = is_numeric(&a) && is_numeric(&b);
        let needs = match op {
            And | Or if !both_boolean => Some("`boolean` operands"),
            Add | Subtract | Multiply | Divide | Remainder | Less | LessEqual | Greater
            | GreaterEqual
                if !both_numeric =>
            {
                Some("numbers")
            }
            _ => None,
        };
        if let Some(needs) = needs {
            let message = format!(
                "operator `{}` needs {needs}, found `{}` and `{}`",
                symbol(op),
                type_name(&a),
                type_name(&b)
            );
            if either_nullable {
                let help = "check for `null` first, or give a fallback with `??`";
                return self.fail_with_help(pos, message, help);
            }
            if matches!(a, Type::Union(_)) || matches!(b, Type::Union(_)) {
                return self.fail_with_help(pos, message, CHECK_FIRST);
            }
            if matches!(a, Type::Tagged(_)) || matches!(b, Type::Tagged(_)) {
                let help = "check which each one is first, with its `kind`";
                return self.fail_with_help(pos, message, help);
            }
            return self.fail(pos, message);
        }
        let comparable = both_boolean || both_numeric || both_string || same_object;
        if matches!(op, Equal | NotEqual) && !comparable {
            if matches!((&a, &b), (Type::Array(_), Type::Array(_))) {
                return self.fail(pos, "comparing arrays is not supported yet");
            }
            let message = format!(
                "cannot compare `{}` with `{}`",
                type_name(&a),
                type_name(&b)
            );
            if matches!(a, Type::Union(_)) || matches!(b, Type::Union(_)) {
                return self.fail_with_help(pos, message, CHECK_FIRST);
            }
            if matches!(a, Type::Tagged(_)) || matches!(b, Type::Tagged(_)) {
                let help = "check which each one is first, with its `kind`";
                return self.fail_with_help(pos, message, help);
            }
            return self.fail(pos, message);
        }

        // Two `i32` values stay `i32`. A mix becomes two `number`s, and so does
        // anything divided.
        let keep = both_boolean || both_string || same_object || (a == b && op != Divide);
        let (left, right) = if keep {
            (left, right)
        } else {
            (to_number(left), to_number(right))
        };
        let ty = match op {
            Add | Subtract | Multiply | Remainder => left.ty.clone(),
            Divide => Type::Number,
            Equal | NotEqual | Less | LessEqual | Greater | GreaterEqual | And | Or => {
                Type::Boolean
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
        })
    }

    /// Types both sides of an operator. If one side is made of literals only, it
    /// is typed second, using the other side's type as its hint.
    pub(crate) fn operands(
        &mut self,
        left: &ast::Expr,
        right: &ast::Expr,
        hint: Option<&Type>,
    ) -> (Option<typed::Expr>, Option<typed::Expr>) {
        match (is_constant(left), is_constant(right)) {
            (true, false) => {
                let right = self.value(right, hint);
                let hint = right.as_ref().map(|r| r.ty.clone()).or(hint.cloned());
                (self.value(left, hint.as_ref()), right)
            }
            (false, true) => {
                let left = self.value(left, hint);
                let hint = left.as_ref().map(|l| l.ty.clone()).or(hint.cloned());
                (left, self.value(right, hint.as_ref()))
            }
            _ => (self.value(left, hint), self.value(right, hint)),
        }
    }
}
