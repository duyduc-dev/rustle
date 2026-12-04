//! The expressions directly inside an expression.

use tsrs_checker::typed::{Expr, ExprKind, ObjectPart};

/// The expressions directly inside this one.
pub(crate) fn children(expr: &Expr) -> Vec<&Expr> {
    match &expr.kind {
        ExprKind::Number(_)
        | ExprKind::Integer(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Variable(_)
        | ExprKind::Counter(_)
        | ExprKind::SharedVariable(_)
        | ExprKind::Global(_)
        // What is inside an arrow function runs later, if at all.
        | ExprKind::Arrow(_)
        | ExprKind::FunctionRef(_)
        | ExprKind::This
        | ExprKind::Null
        | ExprKind::DateNow
        | ExprKind::Absent => Vec::new(),
        ExprKind::Apply { callee, args } => std::iter::once(&**callee).chain(args).collect(),
        ExprKind::ArrayCall {
            object,
            callback,
            initial,
            ..
        } => [Some(object), Some(callback), initial.as_ref()]
            .into_iter()
            .flatten()
            .map(|child| &**child)
            .collect(),
        ExprKind::Unary { operand: inner, .. }
        | ExprKind::Widen(inner)
        | ExprKind::ToI32(inner)
        | ExprKind::ToStr(inner)
        | ExprKind::Length(inner)
        | ExprKind::Pop(inner)
        | ExprKind::Shift(inner)
        | ExprKind::Truthy(inner)
        | ExprKind::Present(inner)
        | ExprKind::NewWeak(inner)
        | ExprKind::EnumName { index: inner, .. }
        | ExprKind::DerefWeak(inner)
        | ExprKind::Field { object: inner, .. }
        | ExprKind::Wrap(inner)
        | ExprKind::NewError { message: inner, .. }
        | ExprKind::ErrorFrom(inner)
        | ExprKind::ErrorPart { error: inner, .. }
        | ExprKind::InstanceOf { value: inner, .. }
        | ExprKind::IsInstance { value: inner, .. }
        | ExprKind::Downcast(inner)
        | ExprKind::Unwrap(inner)
        | ExprKind::WidenNullable(inner)
        | ExprKind::Convert(inner)
        | ExprKind::Upcast(inner)
        | ExprKind::Spread(inner)
        | ExprKind::Kind(inner)
        | ExprKind::SharedField { object: inner, .. }
        | ExprKind::IsType { value: inner, .. }
        | ExprKind::IsNullValue { value: inner, .. }
        | ExprKind::IsNull { value: inner, .. } => vec![inner],
        ExprKind::Coalesce { left, right } => vec![left, right],
        ExprKind::Or { left, kept, right } => vec![left, kept, right],
        ExprKind::Optional { object, body, .. } => vec![object, body],
        ExprKind::Conditional {
            condition,
            then_value,
            else_value,
        } => vec![condition, then_value, else_value],
        ExprKind::ObjectLiteral { fields, .. } => fields.iter().map(|(_, value)| value).collect(),
        ExprKind::SpreadObject { parts, .. } => parts
            .iter()
            .map(|part| match part {
                ObjectPart::Spread(value) | ObjectPart::Field(_, value) => value,
            })
            .collect(),
        ExprKind::MethodCall { object, args, .. }
        | ExprKind::StringCall { object, args, .. }
        | ExprKind::ListCall { object, args, .. }
        | ExprKind::CollectionCall { object, args, .. } => {
            std::iter::once(&**object).chain(args).collect()
        }
        ExprKind::Binary { left, right, .. } => vec![left, right],
        ExprKind::RegExpTest { regexp, text } => vec![regexp, text],
        ExprKind::RegExpProperty { regexp, .. } => vec![regexp],
        ExprKind::RegExpSetLastIndex { regexp, value } => vec![regexp, value],
        ExprKind::Effect { read, .. } => vec![read],
        ExprKind::NewDate(arg) => arg.iter().map(|arg| &**arg).collect(),
        ExprKind::DateGet { date, args, .. } => std::iter::once(&**date).chain(args).collect(),
        ExprKind::DateSet { date, args, .. } => std::iter::once(&**date).chain(args).collect(),
        ExprKind::NewRegExp { pattern, flags } => std::iter::once(&**pattern)
            .chain(flags.as_deref())
            .collect(),
        ExprKind::CharAt { object, index } | ExprKind::ElementAt { object, index } => {
            vec![object, index]
        }
        ExprKind::TupleItem { object, .. } => vec![object],
        ExprKind::Push { object, value, .. } | ExprKind::Unshift { object, value, .. } => {
            vec![object, value]
        }
        ExprKind::Call { args: parts, .. }
        | ExprKind::New { args: parts, .. }
        | ExprKind::Concat(parts)
        | ExprKind::ArrayLiteral(parts)
        | ExprKind::NewDateParts(parts)
        | ExprKind::DateStatic { args: parts, .. }
        | ExprKind::TupleLiteral(parts)
        | ExprKind::Console { args: parts, .. }
        | ExprKind::NewCollection(parts)
        | ExprKind::Dom { args: parts, .. }
        | ExprKind::Math { args: parts, .. }
        | ExprKind::NumberOp { args: parts, .. } => parts.iter().collect(),
        ExprKind::Slice { object, start, end } => [Some(object), start.as_ref(), end.as_ref()]
            .into_iter()
            .flatten()
            .map(|child| &**child)
            .collect(),
    }
}
