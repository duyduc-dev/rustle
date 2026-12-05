//! `enum`: a member is a number or a text, and the enum is the type of its members.
//! In Rust a numeric enum is an `i32` and a text enum is a string: only the checker
//! tells it from a plain number or text.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, EnumValue, Nothing, Pos, Type};

impl Checker {
    /// What an enum is made of: an `i32` for numbers, a `string` for texts.
    pub(crate) fn enum_underlying(&self, name: &str) -> Type {
        match self.enums.get(name) {
            Some(declared) if declared.text => Type::String,
            _ => Type::I32,
        }
    }

    /// `Color.Red`
    pub(crate) fn enum_member(&mut self, name: &str, member: &str) -> Option<typed::Expr> {
        let declared = self.enums.get(name)?;
        let found = declared.members.iter().find(|m| m.name == member)?;
        let kind = match &found.value {
            EnumValue::Number(value) => typed::ExprKind::Integer(*value),
            EnumValue::Text(text) => typed::ExprKind::String(text.encode_utf16().collect()),
        };
        Some(typed::Expr {
            ty: Type::Enum(name.to_string()),
            kind,
        })
    }

    /// Is this a number written out that some member of the enum has?
    fn is_member_value(&self, name: &str, index: &typed::Expr) -> bool {
        let written = match index.kind {
            typed::ExprKind::Integer(n) => f64::from(n),
            typed::ExprKind::Number(n) => n,
            _ => return false,
        };
        self.enums.get(name).is_some_and(|declared| {
            declared
                .members
                .iter()
                .any(|m| matches!(m.value, EnumValue::Number(v) if f64::from(v) == written))
        })
    }

    /// `Color[value]`: where `value` is a member there is a name, and where it is any
    /// other number there may not be, as in JS.
    pub(crate) fn enum_name(
        &mut self,
        pos: Pos,
        name: &str,
        index: &ast::Expr,
    ) -> Option<typed::Expr> {
        let checked = self.value(index, Some(&Type::Number))?;
        let (ty, always, index) = match &checked.ty {
            Type::Enum(of) if of == name => (Type::String, true, retyped(checked, Type::I32)),
            // A number written out that is the value of a member has its name.
            Type::I32 | Type::Number if self.is_member_value(name, &checked) => {
                (Type::String, true, checked)
            }
            Type::I32 | Type::Number => (
                Type::Nullable(Box::new(Type::String), Nothing::Undefined),
                false,
                checked,
            ),
            other => {
                let found = type_name(other);
                return self.fail(pos, format!("expected `number`, found `{found}`"));
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::EnumName {
                name: name.to_string(),
                index: Box::new(index),
                always,
            },
        })
    }

    /// The two sides of an operator, one of which is an enum: a number or a text
    /// where JavaScript compares or calculates with them, and an error where `tsc`
    /// says the two cannot be compared.
    pub(crate) fn enum_operands(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: typed::Expr,
        right: typed::Expr,
    ) -> Option<(typed::Expr, typed::Expr)> {
        let comparing = matches!(op, BinaryOp::Equal | BinaryOp::NotEqual);
        if comparing {
            let text_enum =
                |ty: &Type| matches!(ty, Type::Enum(n) if self.enum_underlying(n) == Type::String);
            let different = left.ty != right.ty;
            // Two enums are not compared, and nor is a text enum with other text.
            if different
                && (text_enum(&left.ty) || text_enum(&right.ty) || both_enums(&left, &right))
            {
                let message = format!(
                    "cannot compare `{}` with `{}`",
                    type_name(&left.ty),
                    type_name(&right.ty)
                );
                return self.fail(pos, message);
            }
        } else if both_enums(&left, &right) && left.ty != right.ty {
            let message = format!(
                "cannot use `{}` and `{}` together",
                type_name(&left.ty),
                type_name(&right.ty)
            );
            return self.fail(pos, message);
        }
        Some((self.enum_as_value(left), self.enum_as_value(right)))
    }

    /// A member of an enum as the number or text it is.
    pub(crate) fn enum_as_value(&self, expr: typed::Expr) -> typed::Expr {
        match &expr.ty {
            Type::Enum(name) => {
                let ty = self.enum_underlying(name);
                retyped(expr, ty)
            }
            _ => expr,
        }
    }
}

fn both_enums(left: &typed::Expr, right: &typed::Expr) -> bool {
    matches!((&left.ty, &right.ty), (Type::Enum(_), Type::Enum(_)))
}

/// The same value as another type: they are made the same way in Rust.
fn retyped(expr: typed::Expr, ty: Type) -> typed::Expr {
    typed::Expr {
        ty,
        kind: expr.kind,
    }
}
