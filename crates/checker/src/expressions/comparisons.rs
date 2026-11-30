//! Comparisons with `null` and with a `kind`.

use crate::conversions::to_number;
use crate::conversions::without_null;
use crate::conversions::wrap;
use crate::diagnostics::describe_kind;
use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Pos, Type};

impl Checker {
    /// `object.kind === "..."` where `object` is declared as a union: a question
    /// about which member it holds. `None` if it is something else, to be
    /// checked as an ordinary comparison.
    pub(crate) fn kind_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        object: &ast::Expr,
        tag: &str,
    ) -> Option<Option<typed::Expr>> {
        let Some(whole) = self.raw(object, None) else {
            return Some(None);
        };
        let members = match without_null(&whole.ty) {
            Type::Tagged(members) => members.clone(),
            _ => return None,
        };
        // It must be known not to be `null` here.
        if let ExprKind::Variable { id, name } = &object.kind {
            let current = self.read(*id, name).ty;
            if matches!(current, Type::Nullable(_)) {
                return Some(self.may_be_null(object, &current));
            }
        } else if matches!(whole.ty, Type::Nullable(_)) {
            return Some(self.may_be_null(object, &whole.ty));
        }
        let Some(member) = self.member_with_tag(&members, tag) else {
            let message = format!("{} is never \"{tag}\"", describe_kind(object));
            return Some(self.fail(pos, message));
        };
        Some(Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::IsType {
                value: Box::new(whole),
                member: Type::Object(member),
                negated: op == BinaryOp::NotEqual,
            },
        }))
    }

    /// `value === null` and `value !== null`
    pub(crate) fn null_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> Option<typed::Expr> {
        let other = match (&left.kind, &right.kind) {
            (ExprKind::Null, ExprKind::Null) => {
                return self.fail(pos, "comparing `null` with `null` is always the same");
            }
            (ExprKind::Null, _) => right,
            _ => left,
        };
        let checked = self.raw(other, None)?;
        if !matches!(checked.ty, Type::Nullable(_)) {
            let found = type_name(&checked.ty);
            return self.fail(pos, format!("a `{found}` is never `null`"));
        }
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::IsNull {
                value: Box::new(checked),
                negated: op == BinaryOp::NotEqual,
            },
        })
    }

    /// `===` or `!==` where at least one side may be null.
    pub(crate) fn nullable_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: typed::Expr,
        right: typed::Expr,
    ) -> Option<typed::Expr> {
        let a = without_null(&left.ty).clone();
        let b = without_null(&right.ty).clone();
        let numbers = is_numeric(&a) && is_numeric(&b);
        let comparable = matches!(
            a,
            Type::Boolean | Type::String | Type::Object(_) | Type::Element | Type::Input
        );
        if matches!((&a, &b), (Type::Array(_), Type::Array(_))) {
            return self.fail(pos, "comparing arrays is not supported yet");
        }
        if !(numbers || (a == b && comparable)) {
            return self.fail(
                pos,
                format!(
                    "cannot compare `{}` with `{}`",
                    type_name(&left.ty),
                    type_name(&right.ty)
                ),
            );
        }
        // Both sides become `T | null` with the same `T`.
        let inner = if a == b { a } else { Type::Number };
        let adapt = |side: typed::Expr| {
            let target = Type::Nullable(Box::new(inner.clone()));
            if side.ty == target {
                side
            } else if matches!(side.ty, Type::Nullable(_)) {
                typed::Expr {
                    ty: target,
                    kind: typed::ExprKind::WidenNullable(Box::new(side)),
                }
            } else if inner == Type::Number {
                wrap(to_number(side))
            } else {
                wrap(side)
            }
        };
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::Binary {
                op,
                left: Box::new(adapt(left)),
                right: Box::new(adapt(right)),
            },
        })
    }
}
