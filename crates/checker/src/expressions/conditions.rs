//! Conditions and `typeof`.

use crate::conversions::members_of;
use crate::diagnostics::describe;
use crate::narrow::kinds_of;
use crate::narrow::tag_kind;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type, TypeTag};

impl Checker {
    /// The condition of an `if` or a loop. TS accepts any value here; tsrs does
    /// not.
    pub(crate) fn condition(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, Some(&Type::Boolean))?;
        if checked.ty == Type::Boolean {
            return Some(checked);
        }
        let subject = match &expr.kind {
            ExprKind::Variable { name, .. } => name.as_str(),
            _ => "...",
        };
        if matches!(
            checked.ty,
            Type::Object(_)
                | Type::Function { .. }
                | Type::Element
                | Type::Input
                | Type::KeyboardEvent
                | Type::SubmitEvent
        ) {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("a condition must be a `boolean`, found `{found}`"),
            );
        }
        if matches!(checked.ty, Type::Union(_) | Type::Tagged(_)) {
            let message = format!(
                "a condition must be a `boolean`, found `{}`",
                type_name(&checked.ty)
            );
            return self.needs_narrowing(expr.pos, expr, message, None);
        }
        let comparison = match checked.ty {
            Type::Nullable(_, nothing) => format!("{subject} !== {}", nothing.word()),
            Type::String => format!("{subject} !== \"\""),
            Type::Array(..) => format!("{subject}.length > 0"),
            _ => format!("{subject} !== 0"),
        };
        self.fail_with_help(
            expr.pos,
            format!(
                "a condition must be a `boolean`, found `{}`",
                type_name(&checked.ty)
            ),
            format!("compare explicitly, for example `{comparison}`"),
        )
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
