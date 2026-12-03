//! Conditions and `typeof`.

use crate::conversions::members_of;
use crate::diagnostics::describe;
use crate::narrow;
use crate::narrow::kinds_of;
use crate::narrow::tag_kind;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Pos, Type, TypeTag};

impl Checker {
    /// The condition of an `if` or a loop, or what `!` is given. As in
    /// JavaScript, any value can be one.
    pub(crate) fn condition(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        // The sides of `&&` and `||` are conditions too, of any types.
        if let ExprKind::Binary {
            op: op @ (BinaryOp::And | BinaryOp::Or),
            left,
            right,
        } = &expr.kind
        {
            return self.logical_condition(*op, left, right);
        }
        // `null` and `undefined` are both false.
        let checked = self.either(expr, None)?;
        if checked.ty == Type::Boolean {
            return Some(checked);
        }
        if !can_be_condition(&checked.ty) {
            let found = type_name(&checked.ty);
            let message = format!("a condition cannot be a `{found}`");
            return self.needs_narrowing(expr.pos, expr, message, None);
        }
        Some(typed::Expr {
            ty: Type::Boolean,
            // Both `null` and `undefined` are false.
            kind: typed::ExprKind::Truthy(Box::new(crate::conversions::collapse(checked))),
        })
    }

    fn logical_condition(
        &mut self,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> Option<typed::Expr> {
        let facts = self.facts(left);
        let checked_left = self.condition(left);
        let before = self.narrowed.clone();
        let proved = if op == BinaryOp::And {
            facts.when_true
        } else {
            facts.when_false
        };
        // The right side runs only when the left one allows it.
        self.narrowed = narrow::both(&before, &proved);
        let checked_right = self.condition(right);
        self.narrowed = before;
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::Binary {
                op,
                left: Box::new(checked_left?),
                right: Box::new(checked_right?),
            },
        })
    }

    /// `typeof value === "tag"`
    pub(crate) fn typeof_is(
        &mut self,
        pos: Pos,
        value: &ast::Expr,
        tag: TypeTag,
        negated: bool,
    ) -> Option<typed::Expr> {
        let checked = self.raw(value, None)?;
        let (members, nothing) = members_of(&checked.ty);
        let nullable = nothing.is_some();
        let found = members
            .iter()
            .find(|member| kinds_of(member).contains(&tag_kind(tag)));
        let asked = match tag {
            TypeTag::Number => "number",
            TypeTag::String => "string",
            TypeTag::Boolean => "boolean",
        };
        let Some(member) = found.cloned() else {
            let subject = describe(value);
            return self.fail(pos, format!("{subject} is never a `{asked}`"));
        };
        let single = members.len() == 1;
        if single && !nullable {
            let subject = describe(value);
            return self.fail(pos, format!("{subject} is always a `{asked}`"));
        }
        let value = Box::new(checked);
        Some(typed::Expr {
            ty: Type::Boolean,
            // With one member, the question is only whether it is `null`.
            kind: if single {
                typed::ExprKind::IsNull {
                    value,
                    negated: !negated,
                }
            } else {
                typed::ExprKind::IsType {
                    value,
                    member,
                    negated,
                }
            },
        })
    }
}

/// Whether tsrs can tell if a value of this type counts as true. A union of
/// kinds, such as `number | string`, it cannot yet.
fn can_be_condition(ty: &Type) -> bool {
    match ty {
        Type::Union(_) | Type::Void => false,
        Type::Nullable(inner, _) => can_be_condition(inner),
        _ => true,
    }
}
