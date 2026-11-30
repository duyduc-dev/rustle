//! Writes one expression, handing each kind to its own method.

use crate::expressions::number;
use crate::generator::Generator;
use crate::names::{global_name, rust_name};
use tsrs_checker::typed::{Expr, ExprKind};

impl Generator {
    pub(crate) fn expression(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Number(value) => number(*value),
            ExprKind::Integer(value) => value.to_string(),
            ExprKind::Boolean(value) => value.to_string(),
            ExprKind::String(units) => {
                self.uses_str = true;
                self.string_literal(units)
            }
            ExprKind::Variable(name) => self.variable_value(name, &expr.ty),
            ExprKind::SharedVariable(name) => format!("{}.get()", rust_name(name)),
            ExprKind::Global(name) => format!("{}.read()", global_name(name)),
            ExprKind::This => {
                self.uses_rc = true;
                format!("Rc::clone({})", self.reference(expr))
            }

            // Functions and calls.
            ExprKind::Arrow(arrow) => self.stored_arrow(arrow),
            ExprKind::FunctionRef(name) => {
                self.uses_rc = true;
                format!("Rc::new({})", rust_name(name))
            }
            ExprKind::Apply { callee, args } => self.apply_text(callee, args),
            ExprKind::Call { callee, args } => {
                let args = self.list(args);
                format!("{}({args})", rust_name(callee))
            }
            ExprKind::New { class, args } => {
                let args = self.list(args);
                format!("{}::new({args})", rust_name(class))
            }
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => self.method_call_text(object, method, args),

            // Operators.
            ExprKind::Unary { op, operand } => self.unary_text(*op, operand),
            ExprKind::Binary { op, left, right } => self.binary_text(*op, left, right),
            ExprKind::Widen(inner) => format!("f64::from({})", self.expression(inner)),
            ExprKind::ToI32(inner) => {
                self.uses_to_i32 = true;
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
            ExprKind::Console { method, args } => self.console_text(*method, args),
            ExprKind::NewCollection(args) => self.new_collection_text(&expr.ty, args),
            ExprKind::CollectionCall {
                object,
                method,
                args,
            } => self.collection_text(object, *method, args),
            ExprKind::Optional { object, name, body } => self.optional_text(object, name, body),

            // Values that may be null.
            ExprKind::Null => "None".to_string(),
            ExprKind::Wrap(inner) => format!("Some({})", self.expression(inner)),
            ExprKind::Unwrap(inner) => self.unwrap_text(inner, &expr.ty),
            ExprKind::WidenNullable(inner) => {
                format!("{}.map(f64::from)", self.expression(inner))
            }
            ExprKind::IsNull { value, negated } => self.null_check(value, *negated),
            ExprKind::Coalesce { left, right } => self.coalesce_text(left, right),

            // Unions.
            ExprKind::Convert(inner) => self.conversion(inner, &expr.ty),
            ExprKind::Kind(object) => self.kind(object),
            ExprKind::SharedField { object, field } => self.shared_field(object, field, &expr.ty),
            ExprKind::IsType {
                value,
                member,
                negated,
            } => self.type_check(value, member, *negated),

            // Objects.
            ExprKind::ObjectLiteral { name, fields } => self.object_value(name, fields),
            ExprKind::SpreadObject {
                name,
                parts,
                fields,
            } => self.spread_object_text(name, parts, fields),
            ExprKind::Spread(_) => unreachable!("written with the array around it"),
            ExprKind::Field { object, field } => {
                let object = self.borrowed(object);
                format!("{object}.{}.get()", rust_name(field))
            }

            // Strings and arrays.
            ExprKind::Concat(_)
            | ExprKind::ToStr(_)
            | ExprKind::Length(_)
            | ExprKind::CharAt { .. }
            | ExprKind::ElementAt { .. }
            | ExprKind::StringCall { .. }
            | ExprKind::Slice { .. }
            | ExprKind::ArrayLiteral(_)
            | ExprKind::Push { .. }
            | ExprKind::Pop(_)
            | ExprKind::Shift(_)
            | ExprKind::Unshift { .. }
            | ExprKind::ListCall { .. }
            | ExprKind::ArrayCall { .. } => self.collection(expr),

            // The page.
            ExprKind::Dom { op, args } => self.dom(*op, args),
        }
    }

    /// A string or array expression.
    fn collection(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            // Strings.
            ExprKind::Concat(parts) => self.joined(parts),
            ExprKind::ToStr(inner) => self.text_of(inner),
            ExprKind::Length(object) => format!("{}.length()", self.borrowed(object)),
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

            // Arrays.
            ExprKind::ArrayLiteral(items) => self.array_literal_text(items),
            ExprKind::Push { object, value } => {
                let object = self.borrowed(object);
                format!("{object}.push({})", self.expression(value))
            }
            ExprKind::Pop(object) => format!("{}.pop()", self.borrowed(object)),
            ExprKind::Shift(object) => format!("{}.shift()", self.borrowed(object)),
            ExprKind::Unshift { object, value } => {
                let object = self.borrowed(object);
                format!("{object}.unshift({})", self.expression(value))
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
            } => self.array_call(
                object,
                *method,
                callback,
                index.as_ref(),
                initial.as_deref(),
            ),
            _ => unreachable!("every other kind is written by `expression`"),
        }
    }
}
