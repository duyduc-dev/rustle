//! Writes one expression, handing each kind to its own method.

use crate::expressions::number;
use crate::expressions::{UNARY, precedence};
use crate::generator::Generator;
use crate::names::{global_name, rust_name};
use crate::needs::Need;
use crate::program::enum_name_function;
use crate::statements::once_name;
use crate::throws::method_key;
use tsrs_checker::typed::{Expr, ExprKind, Nothing, Type};

/// What the value may be instead of one, if it may be.
fn inner_ty(expr: &Expr) -> Option<Nothing> {
    match &expr.ty {
        Type::Nullable(_, nothing) => Some(*nothing),
        _ => None,
    }
}

impl Generator {
    pub(crate) fn expression(&mut self, expr: &Expr) -> String {
        let text = self.expression_text(expr);
        if expr.ty == Type::Never {
            // The call of a function that never returns: the block has the type
            // `!`, which fits wherever a value of any type is wanted.
            return format!("{{ let _ = {text}; unreachable!() }}");
        }
        text
    }

    fn expression_text(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Number(value) => number(*value),
            ExprKind::Integer(value) => value.to_string(),
            ExprKind::Boolean(value) => value.to_string(),
            ExprKind::String(units) => {
                self.need(Need::Str);
                self.string_literal(units)
            }
            ExprKind::Variable(name) => self.variable_value(name, &expr.ty),
            ExprKind::Counter(name) => self.counter_value(name),
            ExprKind::Truthy(value) => self.truthy(value),
            ExprKind::Present(value_expr) => {
                let value = self.wrap(value_expr, precedence(value_expr) < UNARY);
                let message = "a value is missing where `!` or `as` says there is one";
                // A `T | null | undefined` has two layers to take off.
                let again = if matches!(inner_ty(value_expr), Some(Nothing::Both)) {
                    format!(".expect(\"{message}\")")
                } else {
                    String::new()
                };
                format!("{value}.expect(\"{message}\"){again}")
            }
            ExprKind::EnumName {
                name,
                index,
                always,
            } => {
                self.enum_names.insert(name.clone());
                let value = match index.ty {
                    Type::Number => self.whole(index),
                    _ => format!("f64::from({})", self.whole(index)),
                };
                let call = format!("{}({value})", enum_name_function(name));
                if *always {
                    format!("{call}.expect(\"a member of the enum\")")
                } else {
                    call
                }
            }
            ExprKind::NewWeak(value) => {
                self.need(Need::Rc);
                match value.ty {
                    Type::Object(_) => format!("Rc::downgrade(&{})", self.expression(value)),
                    _ => format!("{}.downgrade()", self.borrowed(value)),
                }
            }
            ExprKind::DerefWeak(weak) => {
                let call = match &weak.ty {
                    Type::WeakRef(target) if matches!(**target, Type::Object(_)) => "upgrade",
                    _ => "try_upgrade",
                };
                format!("{}.{call}()", self.borrowed(weak))
            }
            ExprKind::Or { left, kept, right } => self.or_text(left, kept, right),
            ExprKind::SharedVariable(name) => format!("{}.get()", rust_name(name)),
            ExprKind::Global(name) if self.once.contains(name) => {
                self.variable_value(&once_name(name), &expr.ty)
            }
            ExprKind::Global(name) => format!("{}.read()", global_name(name)),
            ExprKind::This => {
                self.need(Need::Rc);
                format!("Rc::clone({})", self.reference(expr))
            }

            // Functions and calls.
            ExprKind::Arrow(arrow) => self.stored_arrow(arrow),
            ExprKind::FunctionRef(name) => {
                self.need(Need::Rc);
                format!("Rc::new({})", self.function_path(name))
            }
            ExprKind::Apply { callee, args } => self.apply_text(callee, args),
            ExprKind::Call { callee, args } => {
                let args = self.list(args);
                let call = format!("{}({args})", self.function_path(callee));
                if self.throwers.contains(callee) {
                    self.escaping(call)
                } else {
                    call
                }
            }
            ExprKind::Effect {
                effect,
                read,
                before,
            } => self.effect_text(effect, read, *before),
            ExprKind::NewDate(arg) => {
                self.uses_date = true;
                self.need(Need::JsRuntime);
                match arg {
                    None => "__js::Date::now_date()".to_string(),
                    Some(arg) if arg.ty == Type::String => {
                        format!("__js::Date::from_text({})", self.lent(arg))
                    }
                    Some(arg) => format!("__js::Date::from_ms({})", self.whole(arg)),
                }
            }
            ExprKind::NewDateParts(parts) => {
                self.uses_date = true;
                self.need(Need::JsRuntime);
                format!("__js::Date::from_parts(&[{}])", self.list(parts))
            }
            ExprKind::DateStatic { name, args } => {
                self.need(Need::JsRuntime);
                if name == "UTC" {
                    format!("__js::Date::utc(&[{}])", self.list(args))
                } else {
                    format!("__js::Date::parse({})", self.lent(&args[0]))
                }
            }
            ExprKind::DateNow => {
                self.need(Need::JsRuntime);
                "__js::Date::now()".to_string()
            }
            ExprKind::DateSet { date, name, args } => {
                let date = self.borrowed(date);
                format!("{date}.set({name:?}, &[{}])", self.list(args))
            }
            ExprKind::DateGet { date, name, args } => {
                let date = self.borrowed(date);
                if name == "toISOString" {
                    format!("{date}.iso_string()")
                } else if expr.ty == Type::String {
                    let locale = match args.first() {
                        Some(locale) => format!("Some({})", self.lent(locale)),
                        None => "None".to_string(),
                    };
                    format!("{date}.text({name:?}, {locale})")
                } else {
                    format!("{date}.number({name:?})")
                }
            }
            ExprKind::NewRegExp { pattern, flags } => {
                self.need(Need::JsRuntime);
                match flags {
                    Some(flags) => format!(
                        "__js::RegExp::with_flags({}, {})",
                        self.lent(pattern),
                        self.lent(flags)
                    ),
                    None => format!("__js::RegExp::new({})", self.lent(pattern)),
                }
            }
            ExprKind::RegExpProperty { regexp, name } => {
                let regexp = self.borrowed(regexp);
                match name.as_str() {
                    "source" | "flags" => format!("{regexp}.text_property({name:?})"),
                    "lastIndex" => format!("{regexp}.number_property({name:?})"),
                    _ => format!("{regexp}.flag_property({name:?})"),
                }
            }
            ExprKind::RegExpSetLastIndex { regexp, value } => {
                format!(
                    "{}.set_last_index({})",
                    self.borrowed(regexp),
                    self.whole(value)
                )
            }
            ExprKind::RegExpTest { regexp, text } => {
                format!("{}.test({})", self.borrowed(regexp), self.lent(text))
            }
            ExprKind::NewError { class, message } => {
                self.need(Need::Error);
                format!("Error::new({class:?}, {})", self.whole(message))
            }
            ExprKind::ErrorFrom(object) => {
                self.need(Need::Error);
                format!("{}.__to_error()", self.borrowed(object))
            }
            ExprKind::ErrorPart { error, name } => {
                let error = self.whole(error);
                if *name {
                    format!("{error}.name()")
                } else {
                    format!("{error}.message.clone()")
                }
            }
            ExprKind::InstanceOf { value, class } => {
                format!("{}.is({class:?})", self.whole(value))
            }
            ExprKind::IsInstance { value, class } => self.is_instance_text(value, class),
            ExprKind::Downcast(value) => self.downcast_text(value, &expr.ty),
            ExprKind::New { class, args } => {
                let args = self.list(args);
                let call = format!("{}::new({args})", rust_name(class));
                if self.throwers.contains(&method_key(class, "new")) {
                    self.escaping(call)
                } else {
                    call
                }
            }
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => self.method_call_text(object, method, args),

            // Operators.
            ExprKind::Unary { .. }
            | ExprKind::Binary { .. }
            | ExprKind::Widen(_)
            | ExprKind::ToI32(_)
            | ExprKind::Conditional { .. }
            | ExprKind::Math { .. }
            | ExprKind::NumberOp { .. } => self.arithmetic(expr),

            ExprKind::Console { method, args } => self.console_text(*method, args, &expr.ty),
            ExprKind::Optional { object, name, body } => self.optional_text(object, name, body),

            ExprKind::NewCollection(args) => self.new_collection_text(&expr.ty, args),
            ExprKind::CollectionCall {
                object,
                method,
                args,
            } => self.collection_text(object, *method, args),

            // Values that may be null, and unions.
            ExprKind::Null
            | ExprKind::Absent
            | ExprKind::Wrap(_)
            | ExprKind::Unwrap(_)
            | ExprKind::WidenNullable(_)
            | ExprKind::IsNull { .. }
            | ExprKind::IsNullValue { .. }
            | ExprKind::Coalesce { .. }
            | ExprKind::Convert(_)
            | ExprKind::Upcast(_)
            | ExprKind::Kind(_)
            | ExprKind::SharedField { .. }
            | ExprKind::IsType { .. } => self.choice(expr),

            // Objects.
            ExprKind::ObjectLiteral { .. }
            | ExprKind::SpreadObject { .. }
            | ExprKind::Spread(_)
            | ExprKind::Field { .. } => self.object_expression(expr),

            // Strings and arrays.
            ExprKind::Concat(_)
            | ExprKind::ToStr(_)
            | ExprKind::Length(_)
            | ExprKind::CharAt { .. }
            | ExprKind::ElementAt { .. }
            | ExprKind::StringCall { .. }
            | ExprKind::Slice { .. }
            | ExprKind::ArrayLiteral(_)
            | ExprKind::TupleLiteral(_)
            | ExprKind::TupleItem { .. }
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
}
