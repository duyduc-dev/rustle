//! Error messages, with help, for a value used before a check.

use crate::conversions::nothing_of;
use crate::conversions::without_null;
use crate::state::Checker;
use crate::type_name::type_name;
use tsrs_frontend::ast::{self, ExprKind, Nothing, Pos, Type};

/// How an error message refers to an expression.
pub(crate) fn describe(expr: &ast::Expr) -> String {
    match &expr.kind {
        ExprKind::Variable { name, .. } | ExprKind::Global(name) => format!("`{name}`"),
        ExprKind::Member { object, property } => match &object.kind {
            ExprKind::Variable { name, .. } => format!("`{name}.{property}`"),
            ExprKind::This => format!("`this.{property}`"),
            _ => format!("property `{property}`"),
        },
        _ => "this value".to_string(),
    }
}

/// How an error message refers to the `kind` of an expression.
pub(crate) fn describe_kind(object: &ast::Expr, field: &str) -> String {
    match &object.kind {
        ExprKind::Variable { name, .. } => format!("`{name}.{field}`"),
        _ => format!("this `{field}`"),
    }
}

/// How to deal with a value of type `ty`, which may be nothing.
pub(crate) fn null_help(expr: &ast::Expr, ty: &Type) -> String {
    let word = nothing_of(ty).map_or("null", Nothing::word);
    match &expr.kind {
        ExprKind::Variable { name, .. } => format!(
            "check it first, `if ({name} !== {word}) {{ ... }}`, or give a fallback with `??`"
        ),
        ExprKind::Member { .. } => "only variables are narrowed by a check: copy it into a \
                                    variable first, or give a fallback with `??`"
            .to_string(),
        ExprKind::Global(name) => format!(
            "any call could change `{name}`: copy it into a `const` and check that, or give a \
             fallback with `??`"
        ),
        _ => format!("check for `{word}` first, or give a fallback with `??`"),
    }
}

impl Checker {
    /// Reports a union used as one of its members before a check. `needed` is
    /// the member that would do, if there is just one.
    pub(crate) fn needs_narrowing<T>(
        &mut self,
        pos: Pos,
        expr: &ast::Expr,
        message: String,
        needed: Option<&Type>,
    ) -> Option<T> {
        // A union of objects is told apart by `kind`.
        // `x.kind === "circle"`, or `x.ok` where the tag is a boolean.
        let kind = match needed {
            Some(Type::Object(member)) => self.tag_of(member).map(|tag| {
                let field = &self.types[member].tag_field;
                if self.types[member].tag_boolean {
                    format!("{field} === {tag}")
                } else {
                    format!("{field} === \"{tag}\"")
                }
            }),
            _ => None,
        };
        let objects = matches!(&expr.kind, ExprKind::Variable { id, .. }
            if matches!(without_null(&self.variables[id]), Type::Tagged(_)));
        let tag = needed.and_then(|ty| match ty {
            Type::Number | Type::I32 => Some("number"),
            Type::String => Some("string"),
            Type::Boolean => Some("boolean"),
            _ => None,
        });
        let help = self
            .closure_help(expr)
            .unwrap_or_else(|| match (&expr.kind, tag) {
                (ExprKind::Variable { name, .. }, _) if objects => match kind {
                    Some(kind) => {
                        format!("check which it is first: `if ({name}.{kind})`")
                    }
                    None => "check which it is first, with its `kind`".to_string(),
                },
                (ExprKind::Variable { name, .. }, Some(tag)) => {
                    format!("check what it holds first: `if (typeof {name} === \"{tag}\")`")
                }
                (ExprKind::Variable { .. }, None) => {
                    "check what it holds first, with `typeof`".to_string()
                }
                _ => "copy it into a variable, then check what it holds with `typeof`".to_string(),
            });
        self.fail_with_help(pos, message, help)
    }

    /// Reports a use of something that has not been checked for `null` or
    /// `undefined`, whichever `ty` allows.
    pub(crate) fn may_be_null<T>(&mut self, expr: &ast::Expr, ty: &Type) -> Option<T> {
        let word = nothing_of(ty).map_or("null", Nothing::word);
        let message = format!("{} may be `{word}`", describe(expr));
        let help = match &expr.kind {
            ExprKind::Member { property, .. } => format!(
                "only variables are narrowed by a check: copy it into one first, \
                 `const {property}: {} = ...;`",
                type_name(ty)
            ),
            _ => self
                .closure_help(expr)
                .unwrap_or_else(|| null_help(expr, ty)),
        };
        self.fail_with_help(expr.pos, message, help)
    }

    /// Why checking this variable would not help.
    pub(crate) fn closure_help(&self, expr: &ast::Expr) -> Option<String> {
        let ExprKind::Variable { id, name } = &expr.kind else {
            return None;
        };
        self.assigned_by_closures.contains(id).then(|| {
            format!(
                "an arrow function assigns `{name}`, so a check cannot narrow it: copy it into \
                 a `const` and check that"
            )
        })
    }
}
