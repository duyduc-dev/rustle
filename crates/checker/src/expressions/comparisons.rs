//! Comparisons with `null` and with a `kind`.

use crate::conversions::collapse;
use crate::conversions::nothing_of;
use crate::conversions::nothing_written;
use crate::conversions::to_number;
use crate::conversions::without_null;
use crate::conversions::wrap;
use crate::diagnostics::describe_kind;
use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, Nothing, Pos, Type};

impl Checker {
    /// `object.kind === "..."` where `object` is declared as a union: a question
    /// about which member it holds. `None` if it is something else, to be
    /// checked as an ordinary comparison.
    pub(crate) fn kind_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        object: &ast::Expr,
        (field, boolean): (&str, bool),
        tag: &str,
    ) -> Option<Option<typed::Expr>> {
        let Some(whole) = self.raw(object, None) else {
            return Some(None);
        };
        let members = match without_null(&whole.ty) {
            Type::Tagged(members)
                if self.union_field(members) == field && self.union_flag(members) == boolean =>
            {
                members.clone()
            }
            _ => return None,
        };
        // It must be known not to be `null` here.
        if let ExprKind::Variable { id, name } = &object.kind {
            let current = self.read(*id, name).ty;
            if matches!(current, Type::Nullable(..)) {
                return Some(self.may_be_null(object, &current));
            }
        } else if matches!(whole.ty, Type::Nullable(..)) {
            return Some(self.may_be_null(object, &whole.ty));
        }
        let Some(member) = self.member_with_tag(&members, tag) else {
            let message = format!("{} is never \"{tag}\"", describe_kind(object, field));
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

    /// `"name" in object` where `object` is a union of objects: which member has
    /// the property. `None` if it is something else, to be checked as a `Record`.
    pub(crate) fn union_in(
        &mut self,
        pos: Pos,
        key: &ast::Expr,
        object: &ast::Expr,
    ) -> Option<Option<typed::Expr>> {
        let whole = self.raw(object, None)?;
        let Type::Tagged(members) = without_null(&whole.ty).clone() else {
            return None;
        };
        let ExprKind::String(units) = &key.kind else {
            let message = "write the property name as a text: `\"a\" in x`";
            return Some(self.fail(key.pos, message));
        };
        let name = String::from_utf16_lossy(units);
        // It must be known not to be `null` here.
        if let ExprKind::Variable { id, name: written } = &object.kind {
            let current = self.read(*id, written).ty;
            if matches!(current, Type::Nullable(..)) {
                return Some(self.may_be_null(object, &current));
            }
        } else if matches!(whole.ty, Type::Nullable(..)) {
            return Some(self.may_be_null(object, &whole.ty));
        }
        let union = type_name(&without_null(&whole.ty).clone());
        let member = match self.member_with_field(&members, &name) {
            Ok(member) => member,
            Err((true, _)) => {
                let message = format!("`{name}` is optional in `{union}`: `in` cannot tell");
                return Some(self.fail(pos, message));
            }
            Err((_, true)) => {
                let message = format!(
                    "`{name}` is a property of more than one member of `{union}`: use one that \
                     only one has"
                );
                return Some(self.fail(pos, message));
            }
            Err(_) => {
                let message = format!("no member of `{union}` has a property `{name}`");
                return Some(self.fail(pos, message));
            }
        };
        Some(Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::IsType {
                value: Box::new(whole),
                member: Type::Object(member),
                negated: false,
            },
        }))
    }

    /// `value === null` and `value === undefined`, or `!==`.
    pub(crate) fn null_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> Option<typed::Expr> {
        let (written, other) = match (nothing_written(left), nothing_written(right)) {
            // `??=`, which takes whichever the target may be.
            _ if matches!(right.kind, ExprKind::NullOrUndefined) => (None, left),
            (Some(a), Some(b)) => {
                let message = format!(
                    "comparing `{}` with `{}` is always the same",
                    a.word(),
                    b.word()
                );
                return self.fail(pos, message);
            }
            (Some(written), None) => (Some(written), right),
            (None, Some(written)) => (Some(written), left),
            (None, None) => unreachable!("one side is `null` or `undefined`"),
        };
        let checked = self.raw(other, None)?;
        let may_be = nothing_of(&checked.ty);
        let negated = op == BinaryOp::NotEqual;
        if may_be == Some(Nothing::Both) {
            let kind = match written {
                // Outer `None` is `undefined`.
                Some(Nothing::Undefined) => typed::ExprKind::IsNull {
                    value: Box::new(checked),
                    negated,
                },
                // `Some(None)` is `null`.
                Some(_) => typed::ExprKind::IsNullValue {
                    value: Box::new(checked),
                    negated,
                },
                // `??=` asks about either of them.
                None => typed::ExprKind::IsNull {
                    value: Box::new(collapse(checked)),
                    negated,
                },
            };
            return Some(typed::Expr {
                ty: Type::Boolean,
                kind,
            });
        }
        if may_be.is_none() || written.is_some_and(|written| may_be != Some(written)) {
            let found = type_name(&checked.ty);
            let word = written.map_or_else(
                || "`null` or `undefined`".to_string(),
                |written| format!("`{}`", written.word()),
            );
            let message = format!("a `{found}` is never {word}");
            return match nothing_of(&checked.ty) {
                Some(is) => {
                    let help = format!("compare it with `{}`", is.word());
                    self.fail_with_help(pos, message, help)
                }
                None => self.fail(pos, message),
            };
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
            Type::Boolean
                | Type::String
                | Type::Object(_)
                | Type::Element
                | Type::Input
                | Type::Function { .. }
        );
        let (one, other) = (nothing_of(&left.ty), nothing_of(&right.ty));
        if one.is_some() && other.is_some() && one != other {
            let message = format!(
                "cannot compare `{}` with `{}`",
                type_name(&left.ty),
                type_name(&right.ty)
            );
            let help = "`null` and `undefined` are not equal: give one side a fallback with `??`";
            return self.fail_with_help(pos, message, help);
        }
        let nothing = one.or(other).expect("one side may be nothing");
        if matches!((&a, &b), (Type::Array(..), Type::Array(..))) {
            return self.fail(pos, "comparing arrays is not supported yet");
        }
        if matches!((&a, &b), (Type::Tuple(_), Type::Tuple(_))) {
            return self.fail(pos, "comparing tuples is not supported yet");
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
        // Both sides become the same: `T | null`, or `T | undefined`.
        let inner = if a == b { a } else { Type::Number };
        let adapt = |side: typed::Expr| {
            let target = Type::Nullable(Box::new(inner.clone()), nothing);
            if side.ty == target {
                side
            } else if matches!(side.ty, Type::Nullable(..)) {
                typed::Expr {
                    ty: target,
                    kind: typed::ExprKind::WidenNullable(Box::new(side)),
                }
            } else if inner == Type::Number {
                wrap(to_number(side), nothing)
            } else {
                wrap(side, nothing)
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
