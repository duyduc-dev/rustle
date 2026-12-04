//! The groups of expressions that `expression` hands on.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::types::is_optional_property;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    /// A string or array expression.
    pub(crate) fn collection(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            // Strings.
            ExprKind::Concat(parts) => self.joined(parts),
            ExprKind::ToStr(inner) => self.text_of(inner),
            ExprKind::Length(object) => {
                match self.lent_item(object, &mut |_, item| format!("{item}.length()")) {
                    Some(text) => text,
                    None => format!("{}.length()", self.borrowed(object)),
                }
            }
            ExprKind::CharAt { object, index } | ExprKind::ElementAt { object, index } => {
                self.get_text(object, index)
            }
            ExprKind::StringCall {
                object,
                method,
                args,
            } => self.string_call_text(object, *method, args),
            ExprKind::Slice { object, start, end } => {
                self.slice_text(object, start.as_deref(), end.as_deref())
            }

            // Tuples. `Tuple::<(A, B)>::new` names the items, as the same name
            // serves tuples of every size.
            ExprKind::TupleLiteral(items) => {
                let ty = self.type_text(&expr.ty).replacen("Tuple<", "Tuple::<", 1);
                let items: Vec<String> = items.iter().map(|item| self.expression(item)).collect();
                format!("{ty}::new({})", items.join(", "))
            }
            ExprKind::TupleItem { object, at } => {
                format!("{}.get_{at}()", self.borrowed(object))
            }

            // Arrays.
            ExprKind::ArrayLiteral(items) => self.array_literal_text(items),
            ExprKind::Push {
                object,
                value,
                many,
            } => {
                let method = if *many { "append" } else { "push" };
                let object = self.borrowed(object);
                format!("{object}.{method}({})", self.expression(value))
            }
            ExprKind::Pop(object) => format!("{}.pop()", self.borrowed(object)),
            ExprKind::Shift(object) => format!("{}.shift()", self.borrowed(object)),
            ExprKind::Unshift {
                object,
                value,
                many,
            } => {
                let method = if *many { "prepend" } else { "unshift" };
                let object = self.borrowed(object);
                format!("{object}.{method}({})", self.expression(value))
            }
            ExprKind::ListCall {
                object,
                method,
                args,
            } => self.list_call_text(object, *method, args),
            ExprKind::ArrayCall {
                object,
                method,
                callback,
                index,
                initial,
                with_array,
            } => self.array_call(
                object,
                *method,
                callback,
                index.as_ref(),
                initial.as_deref(),
                *with_array,
            ),
            _ => unreachable!("every other kind is written by `expression`"),
        }
    }

    /// An expression about a value that may be `null` or one of several types.
    pub(crate) fn choice(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            // Values that may be null.
            ExprKind::Null | ExprKind::Absent => "None".to_string(),
            ExprKind::Wrap(inner) => format!("Some({})", self.expression(inner)),
            ExprKind::Unwrap(inner) => self.unwrap_text(inner, &expr.ty),
            ExprKind::WidenNullable(inner) => {
                format!("{}.map(f64::from)", self.expression(inner))
            }
            ExprKind::IsNull { value, negated } => self.null_check(value, *negated),
            ExprKind::IsNullValue { value, negated } => {
                let text = format!("matches!({}, Some(None))", self.borrowed(value));
                if *negated { format!("!{text}") } else { text }
            }
            ExprKind::Coalesce { left, right } => self.coalesce_text(left, right),

            // Unions.
            ExprKind::Convert(inner) => self.conversion(inner, &expr.ty),
            // The same object, as a handle to what the interface says it is.
            ExprKind::Upcast(inner) => {
                let inner = self.expression(inner);
                format!("({inner}) as {}", self.type_text(&expr.ty))
            }
            ExprKind::Kind(object) => self.kind(object),
            ExprKind::SharedField { object, field } => self.shared_field(object, field, &expr.ty),
            ExprKind::IsType {
                value,
                member,
                negated,
            } => self.type_check(value, member, *negated),
            _ => unreachable!("every other kind is written by `expression`"),
        }
    }

    /// Operators, conversions between numbers, and functions about numbers.
    pub(crate) fn arithmetic(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Unary { op, operand } => self.unary_text(*op, operand),
            ExprKind::Binary { op, left, right } => {
                match self.counter_comparison(*op, left, right) {
                    Some(comparison) => comparison,
                    None => self.binary_text(*op, left, right),
                }
            }
            ExprKind::Widen(inner) => format!("f64::from({})", self.expression(inner)),
            ExprKind::ToI32(inner) => {
                self.need(Need::ToI32);
                format!("__to_i32({})", self.expression(inner))
            }

            ExprKind::Conditional {
                condition,
                then_value,
                else_value,
            } => {
                // In parentheses, as it may be part of something larger.
                format!(
                    "({})",
                    self.if_expression(condition, then_value, else_value)
                )
            }
            ExprKind::Math { func, args } => self.math_text(*func, args, &expr.ty),
            ExprKind::NumberOp { func, args } => self.number_op_text(*func, args),
            _ => unreachable!("every other kind is written by `expression`"),
        }
    }

    /// An object literal or a property.
    pub(crate) fn object_expression(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::ObjectLiteral { name, fields } => self.object_value(name, fields),
            ExprKind::SpreadObject {
                name,
                parts,
                fields,
            } => self.spread_object_text(name, parts, fields),
            ExprKind::Spread(_) => unreachable!("written with the array around it"),
            ExprKind::Field { object, field } if matches!(&object.ty, Type::Object(owner) if self.traits.contains_key(owner)) =>
            {
                let object = self.borrowed(object);
                format!("{object}.clone().__get_{field}()")
            }
            ExprKind::Field { object, field } => {
                let optional = matches!(&object.ty, Type::Object(owner)
                    if is_optional_property(&self.stored_type(owner, field)));
                let flat = if optional { ".flatten()" } else { "" };
                let read = |item: &str| format!("{item}.{}.get(){flat}", rust_name(field));
                match self.lent_item(object, &mut |_, item| read(item)) {
                    Some(text) => text,
                    None => {
                        let object = self.borrowed(object);
                        read(&object)
                    }
                }
            }
            _ => unreachable!("every other kind is written by `expression`"),
        }
    }
}
