//! Checks one expression.

use crate::closures::Context;
use crate::conversions::is_ambiguous;
use crate::conversions::wants_text;
use crate::conversions::widen_text;
use crate::expressions::Branches;
use crate::expressions::Chain;
use crate::expressions::number_literal;
use crate::expressions::text_literal;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Nothing, Type};

impl Checker {
    /// An expression used for its value. `expected` is a hint that decides the
    /// type of literals; the result may still have another type. A value of
    /// literal texts is a `string`, unless texts are what is expected.
    pub(crate) fn value(
        &mut self,
        expr: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let checked = self.exact(expr, expected)?;
        Some(if wants_text(expected) {
            checked
        } else {
            widen_text(checked)
        })
    }

    /// `value`, but literal texts stay what they are.
    pub(crate) fn exact(
        &mut self,
        expr: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let checked = self.either(expr, expected)?;
        if is_ambiguous(&checked) {
            let message = "this may be `null` or `undefined`, which tsrs cannot tell apart";
            let help = "give it a fallback first, such as `?? null`";
            return self.fail_with_help(expr.pos, message, help);
        }
        Some(checked)
    }

    /// `exact`, but the value may also be one that is `null` or `undefined`: for
    /// the places that treat both alike.
    pub(crate) fn either(
        &mut self,
        expr: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        if self.gave_up_on(expr) {
            return None;
        }
        let wanted = expected;
        // A literal that could also be `null` takes the other type.
        let expected = match expected {
            // A list element past the end is `undefined`: it needs to know.
            Some(Type::Nullable(_, Nothing::Undefined))
                if matches!(expr.kind, ExprKind::Index { .. }) =>
            {
                expected
            }
            Some(Type::Nullable(inner, _)) => Some(&**inner),
            other => other,
        };
        // In a union, a literal is an `i32` only if the union has that.
        let expected = match expected {
            Some(Type::Union(members)) => members.contains(&Type::I32).then_some(&Type::I32),
            other => other,
        };
        let checked = match &expr.kind {
            ExprKind::Null
            | ExprKind::Undefined
            | ExprKind::NullOrUndefined
            | ExprKind::Number(_)
            | ExprKind::Boolean(_)
            | ExprKind::String(_)
            | ExprKind::Template { .. }
            | ExprKind::Array(_)
            | ExprKind::Object(_)
            | ExprKind::NewCollection { .. }
            | ExprKind::Spread(_) => self.literal(expr, expected),
            ExprKind::Console { .. }
            | ExprKind::Apply { .. }
            | ExprKind::Call { .. }
            | ExprKind::GenericCall { .. }
            | ExprKind::Document { .. }
            | ExprKind::GenericMethodCall { .. }
            | ExprKind::MethodCall { .. } => self.used_call(expr, expected),
            ExprKind::Coalesce { left, right } => self.coalesce(left, right, wanted),
            ExprKind::Present(value) => self.present(value, expected),
            ExprKind::As { value, ty } => self.asserted(value, ty),
            ExprKind::Satisfies { value, ty } => self.satisfied(value, ty),
            ExprKind::AsConst(value) => self.as_const(value, expected),
            ExprKind::Freeze(value) => self.frozen_value(value, expected),
            ExprKind::Defaulted {
                value,
                fallback,
                name,
            } => self.defaulted(value, fallback, name),
            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                let branches = Branches {
                    condition,
                    then_value,
                    else_value,
                };
                self.conditional(expr.pos, branches, expected)
            }
            ExprKind::Math { func, args } => self.math(expr.pos, *func, args, expected),
            ExprKind::NumberOp { func, args } => self.number_call(expr.pos, *func, args),
            ExprKind::TypeofIs {
                value,
                tag,
                negated,
            } => self.typeof_is(expr.pos, value, *tag, *negated),
            ExprKind::Arrow(arrow) => self.arrow(arrow, Context::of(expected)),
            ExprKind::FunctionValue(name) => self.function_value(expr.pos, name),
            ExprKind::Variable { id, name } => Some(self.read(*id, name)),
            ExprKind::Unary { op, operand } => self.unary(expr, *op, operand, expected),
            ExprKind::Binary { op, left, right } => {
                self.binary(expr.pos, *op, left, right, expected)
            }
            ExprKind::Member { object, property } => self.member(expr.pos, object, property),
            ExprKind::Global(name) => self.read_global(name),
            ExprKind::Optional {
                object,
                id,
                name,
                body,
            } => {
                let chain = Chain {
                    object,
                    id: *id,
                    name,
                    body,
                };
                self.optional(expr.pos, chain, false)
            }
            ExprKind::This => self.this(expr.pos),
            ExprKind::New { class, args, .. }
                if self.generic_types.declaration(class).is_some() =>
            {
                self.new_generic(expr.pos, class, args, expected)
            }
            ExprKind::New { class, args, .. } => self.new_object(expr.pos, class, args),
            ExprKind::Index { object, index } => self.index(expr.pos, object, index, expected),
            ExprKind::EnumMember { name, member } => self.enum_member(name, member),
            ExprKind::EnumName { name, index } => self.enum_name(expr.pos, name, index),
            ExprKind::NewError { class, message } => self.new_error(class, message),
            ExprKind::Effect {
                effect,
                read,
                before,
            } => self.effect_value(effect, read, *before),
            ExprKind::NewDate(arg) => self.new_date(expr.pos, arg.as_deref()),
            ExprKind::NewDateParts(parts) => self.new_date_parts(parts),
            ExprKind::DateStatic { name, args } => self.date_static(expr.pos, name, args),
            ExprKind::DateNow => Some(typed::Expr {
                ty: Type::Number,
                kind: typed::ExprKind::DateNow,
            }),
            ExprKind::NewRegExp { pattern, flags } => self.new_regexp(pattern, flags.as_deref()),
            ExprKind::InstanceOf { value, class } => self.instance_of(expr.pos, value, class),
            ExprKind::In { key, object } => self.record_in(expr.pos, key, object),
            ExprKind::NewWeak { ty, value } => self.new_weak(expr.pos, ty.as_ref(), value),
            ExprKind::ObjectView { object, view } => self.object_view(expr.pos, object, *view),
        }?;
        // What ran just now may have changed a top-level variable.
        self.note_code_ran(&checked);
        Some(checked)
    }

    /// A value written out in the source.
    fn literal(&mut self, expr: &ast::Expr, expected: Option<&Type>) -> Option<typed::Expr> {
        match &expr.kind {
            ExprKind::Null => self.fail(
                expr.pos,
                "`null` can only be used where a `T | null` is expected",
            ),
            ExprKind::NullOrUndefined => unreachable!("only compared with"),
            ExprKind::Undefined => self.fail(
                expr.pos,
                "`undefined` can only be used where a `T | undefined` is expected",
            ),
            ExprKind::Number(value) => Some(number_literal(*value, expected)),
            ExprKind::Boolean(value) => Some(typed::Expr {
                ty: Type::Boolean,
                kind: typed::ExprKind::Boolean(*value),
            }),
            ExprKind::String(units) => Some(text_literal(units, expected)),
            // With nothing to put in, it is a literal like any other.
            ExprKind::Template { texts, values } if values.is_empty() => {
                Some(text_literal(&texts[0], expected))
            }
            ExprKind::Template { texts, values } => self.template(texts, values),
            ExprKind::Array(elements) => self.array_literal(expr.pos, elements, expected, false),
            ExprKind::Object(properties) => self.object_literal(expr.pos, properties, expected),
            ExprKind::NewCollection { set, ty, args } => {
                self.new_collection(expr.pos, *set, ty.as_ref(), args, expected)
            }
            // The array and object literals handle their own.
            ExprKind::Spread(_) => self.fail(
                expr.pos,
                "`...` can only be used in an array, an object, `push`, `unshift` and the rest \
                 parameter of a function",
            ),
            _ => unreachable!("only literals come here"),
        }
    }

    /// A call whose result is used, so there must be one.
    fn used_call(&mut self, expr: &ast::Expr, wanted: Option<&Type>) -> Option<typed::Expr> {
        match &expr.kind {
            ExprKind::Console { method, args } if *method == ast::ConsoleMethod::Stringify => {
                self.console(expr.pos, *method, args)
            }
            ExprKind::Console { method, args } if *method == ast::ConsoleMethod::Parse => {
                self.json_parse(expr.pos, args, wanted)
            }
            ExprKind::Console { method, args } if *method == ast::ConsoleMethod::Clone => {
                self.structured_clone(expr.pos, args)
            }
            ExprKind::Console { method, .. } => {
                let name = method.name();
                self.fail(
                    expr.pos,
                    format!("`console.{name}` does not return a value"),
                )
            }
            ExprKind::Apply { callee, args } => {
                let call = self.apply(expr.pos, callee, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, "this function does not return a value");
                }
                Some(call)
            }
            ExprKind::Call { callee, .. } | ExprKind::GenericCall { callee, .. } => {
                let call = self.call(expr)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{callee}` does not return a value"));
                }
                Some(call)
            }
            ExprKind::Document { op, args } => {
                let call = self.document_call(expr.pos, *op, args)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, "this call does not return a value");
                }
                Some(call)
            }
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => {
                let call = self.method_call(expr.pos, object, method, args, wanted)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{method}` does not return a value"));
                }
                Some(call)
            }
            ExprKind::GenericMethodCall {
                object,
                method,
                type_args,
                args,
            } => {
                let call =
                    self.written_method_call(expr.pos, object, method, type_args, args, wanted)?;
                if call.ty == Type::Void {
                    return self.fail(expr.pos, format!("`{method}` does not return a value"));
                }
                Some(call)
            }
            _ => unreachable!("only calls come here"),
        }
    }
}
