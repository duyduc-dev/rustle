//! Writes one expression.

use crate::expressions::COMPARISON;
use crate::expressions::UNARY;
use crate::expressions::binary_precedence;
use crate::expressions::is_nonzero_literal;
use crate::expressions::literal_text;
use crate::expressions::number;
use crate::expressions::precedence;
use crate::expressions::string_literal;
use crate::expressions::symbol;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::objects;
use crate::types::is_copy;
use crate::types::is_object;
use tsrs_checker::typed::{BinaryOp, Expr, ExprKind, Type, UnaryOp};

impl Generator {
    pub(crate) fn expression(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Number(value) => number(*value),
            ExprKind::Integer(value) => value.to_string(),
            ExprKind::Boolean(value) => value.to_string(),
            // Using one of these by value would move it away, so the new owner
            // gets a clone. That copies only a handle.
            ExprKind::Variable(name) => match &expr.ty {
                Type::String
                | Type::Array(_)
                | Type::Element
                | Type::Input
                | Type::KeyboardEvent => {
                    format!("{}.clone()", rust_name(name))
                }
                Type::Union(_) | Type::Tagged(_) if !is_copy(&expr.ty) => {
                    format!("{}.clone()", rust_name(name))
                }
                Type::Nullable(inner) if !is_copy(inner) => {
                    format!("{}.clone()", rust_name(name))
                }
                // Written this way so that a method named `clone` in your code
                // cannot be confused with copying the handle.
                Type::Object(_) | Type::Function { .. } => {
                    self.uses_rc = true;
                    format!("Rc::clone(&{})", rust_name(name))
                }
                _ => rust_name(name),
            },
            ExprKind::SharedVariable(name) => format!("{}.get()", rust_name(name)),
            ExprKind::Arrow(arrow) => self.stored_arrow(arrow),
            ExprKind::FunctionRef(name) => {
                self.uses_rc = true;
                format!("Rc::new({})", rust_name(name))
            }
            ExprKind::Apply { callee, args } => {
                let function = self.borrowed(callee);
                // A closure written in place needs parentheses to be called.
                let function = match callee.kind {
                    ExprKind::Arrow(_) | ExprKind::FunctionRef(_) => format!("({function})"),
                    _ => function,
                };
                format!("{function}({})", self.list(args))
            }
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
            ExprKind::Dom { op, args } => self.dom(*op, args),
            ExprKind::Null => "None".to_string(),
            ExprKind::Wrap(inner) => format!("Some({})", self.expression(inner)),
            // The checker has proved that the value is there.
            ExprKind::Unwrap(inner) => {
                if is_copy(&expr.ty) {
                    format!("{}.unwrap()", self.borrowed(inner))
                } else {
                    format!("{}.unwrap()", self.expression(inner))
                }
            }
            ExprKind::Convert(inner) => self.conversion(inner, &expr.ty),
            ExprKind::Kind(object) => self.kind(object),
            ExprKind::SharedField { object, field } => self.shared_field(object, field, &expr.ty),
            ExprKind::IsType {
                value,
                member,
                negated,
            } => self.type_check(value, member, *negated),
            ExprKind::WidenNullable(inner) => {
                format!("{}.map(f64::from)", self.expression(inner))
            }
            ExprKind::IsNull { value, negated } => {
                let test = if *negated { "is_some" } else { "is_none" };
                format!("{}.{test}()", self.borrowed(value))
            }
            ExprKind::Coalesce { left, right } => {
                // The closure `|| ...` runs only if `left` is `None`.
                let method = match right.ty {
                    Type::Nullable(_) => "or_else",
                    _ => "unwrap_or_else",
                };
                let left = self.expression(left);
                format!("{left}.{method}(|| {})", self.expression(right))
            }
            ExprKind::This => {
                self.uses_rc = true;
                format!("Rc::clone({})", self.reference(expr))
            }
            ExprKind::ObjectLiteral { name, fields } => self.object_value(name, fields),
            ExprKind::Field { object, field } => {
                let object = self.borrowed(object);
                format!("{object}.{}.get()", rust_name(field))
            }
            ExprKind::New { class, args } => {
                let args = self.list(args);
                format!("{}::new({args})", rust_name(class))
            }
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => {
                let object = self.borrowed(object);
                let args = self.list(args);
                format!("{object}.{}({args})", objects::method_name(method))
            }
            // Objects are equal only if they are the very same one.
            ExprKind::Binary {
                op: op @ (BinaryOp::Equal | BinaryOp::NotEqual),
                left,
                right,
            } if is_object(&left.ty) => {
                self.uses_rc = true;
                let compare = if matches!(left.ty, Type::Nullable(_)) {
                    self.uses_same = true;
                    "__same"
                } else {
                    "Rc::ptr_eq"
                };
                let not = if *op == BinaryOp::NotEqual { "!" } else { "" };
                let left = self.reference(left);
                format!("{not}{compare}({left}, {})", self.reference(right))
            }
            ExprKind::Unary { op, operand } => {
                let operator = match op {
                    UnaryOp::Negate => "-",
                    UnaryOp::Not => "!",
                };
                // `-(-x)` rather than `--x`.
                let parens = precedence(operand) <= UNARY;
                format!("{operator}{}", self.wrap(operand, parens))
            }
            ExprKind::Binary {
                op: BinaryOp::Divide,
                left,
                right,
            } if !is_nonzero_literal(left) && !is_nonzero_literal(right) => {
                self.uses_div = true;
                let left = self.expression(left);
                format!("__div({left}, {})", self.expression(right))
            }
            ExprKind::Binary {
                op: BinaryOp::Remainder,
                left,
                right,
            } if left.ty == Type::Number => {
                self.uses_rem = true;
                let left = self.expression(left);
                format!("__rem({left}, {})", self.expression(right))
            }
            ExprKind::Binary {
                op: op @ (BinaryOp::Equal | BinaryOp::NotEqual),
                left,
                right,
            } if literal_text(left).is_some() != literal_text(right).is_some() => {
                // `s == "a"` compares directly, without building a `Str` for "a".
                // Equality is symmetric, so the literal can always go last.
                let (value, text) = match literal_text(right) {
                    Some(text) => (left, text),
                    None => (right, literal_text(left).expect("one side is a literal")),
                };
                format!("{} {} {text:?}", self.comparand(value), symbol(*op))
            }
            ExprKind::Binary { op, left, right } => {
                let own = binary_precedence(*op);
                // Rust rejects chains like `a < b == c` without parentheses.
                let left_parens =
                    precedence(left) < own || (own == COMPARISON && precedence(left) == own);
                // Operators group from the left, so an equal one on the right
                // needs parentheses: `a - (b - c)`.
                let right_parens = precedence(right) <= own;
                // Comparing two strings or elements only reads them.
                let (left, right) = if matches!(left.ty, Type::String | Type::Element | Type::Input)
                {
                    (self.comparand(left), self.comparand(right))
                } else {
                    (self.wrap(left, left_parens), self.wrap(right, right_parens))
                };
                format!("{left} {} {right}", symbol(*op))
            }
            ExprKind::Call { callee, args } => {
                let args = self.list(args);
                format!("{}({args})", rust_name(callee))
            }
            ExprKind::Widen(inner) => format!("f64::from({})", self.expression(inner)),
            ExprKind::ToI32(inner) => {
                self.uses_to_i32 = true;
                format!("__to_i32({})", self.expression(inner))
            }
            ExprKind::String(units) => {
                self.uses_str = true;
                string_literal(units)
            }
            ExprKind::Concat(parts) => self.joined(parts),
            ExprKind::ToStr(inner) => {
                self.uses_str = true;
                // A narrowed union has the same text as the value it came from.
                let inner = match &inner.kind {
                    ExprKind::Convert(whole)
                        if matches!(inner.ty, Type::Union(_))
                            && matches!(whole.ty, Type::Union(_)) =>
                    {
                        whole
                    }
                    _ => inner,
                };
                match &inner.ty {
                    Type::Union(members) => self.union_text(inner, members),
                    _ => format!("Str::from({})", self.expression(inner)),
                }
            }
            ExprKind::Length(object) => format!("{}.length()", self.borrowed(object)),
            ExprKind::ArrayLiteral(items) => {
                self.uses_array = true;
                if items.is_empty() {
                    "Array::new()".to_string()
                } else {
                    let items: Vec<String> =
                        items.iter().map(|item| self.array_item(item)).collect();
                    format!("Array::from_vec(vec![{}])", items.join(", "))
                }
            }
            ExprKind::ElementAt { object, index } => {
                let object = self.borrowed(object);
                format!("{object}.get({})", self.expression(index))
            }
            ExprKind::Push { object, value } => {
                let object = self.borrowed(object);
                format!("{object}.push({})", self.expression(value))
            }
            ExprKind::Pop(object) => format!("{}.pop()", self.borrowed(object)),
            ExprKind::CharAt { object, index } => {
                let object = self.borrowed(object);
                format!("{object}.get({})", self.expression(index))
            }
            ExprKind::Slice { object, start, end } => match (start, end) {
                (None, _) => self.expression(object),
                (Some(start), None) => {
                    let object = self.borrowed(object);
                    format!("{object}.slice_from({})", self.expression(start))
                }
                (Some(start), Some(end)) => {
                    let object = self.borrowed(object);
                    let start = self.expression(start);
                    format!("{object}.slice({start}, {})", self.expression(end))
                }
            },
        }
    }
}
