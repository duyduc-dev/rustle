//! Moving values into, out of and between unions.

use crate::expressions::{peek_layers, unwrap_layers};
use crate::generator::Generator;
use crate::needs::Need;
use crate::types::is_copy;
use crate::unions::accessor;
use crate::unions::members_of;
use crate::unions::target;
use crate::unions::variant;
use tsrs_checker::typed::{Expr, Nothing, Type};

impl Generator {
    /// A value seen as type `to`: put into a union, taken out of one, or moved
    /// between two. Either may also be able to be `null`.
    pub(crate) fn conversion(&mut self, value: &Expr, to: &Type) -> String {
        let from = &value.ty;
        match (from, to) {
            // Between the layers of a `T | null | undefined` and one of its
            // halves. Taking the empty ones out of the outer layer is the same
            // for both halves, because the check has left only one of them.
            (Type::Nullable(inner, Nothing::Both), Type::Nullable(wanted, nothing))
                if *nothing != Nothing::Both =>
            {
                let layer = format!("{}.flatten()", self.expression(value));
                if inner == wanted {
                    return layer;
                }
                let body = self.converted_text("value".to_string(), inner, wanted);
                format!("{layer}.map(|value| {body})")
            }
            (Type::Nullable(inner, nothing), Type::Nullable(wanted, Nothing::Both))
                if *nothing != Nothing::Both =>
            {
                let value = self.expression(value);
                let body = self.converted_text("value".to_string(), inner, wanted);
                let item = if inner == wanted {
                    value.clone()
                } else {
                    format!("{value}.map(|value| {body})")
                };
                // `null` (`None` in a `T | null`) becomes `Some(None)`; an absent
                // `undefined` stays `None`.
                match nothing {
                    Nothing::Null => format!("Some({item})"),
                    _ => format!("{item}.map(Some)"),
                }
            }
            (Type::Nullable(from, _), Type::Nullable(to, _)) => {
                let value = self.expression(value);
                if from == to {
                    return value;
                }
                let body = self.converted_text("value".to_string(), from, to);
                format!("{value}.map(|value| {body})")
            }
            // The checker has proved that the value is there.
            (Type::Nullable(inner, _), to) => {
                let present = if members_of(to).is_some() {
                    format!("{}{}", self.expression(value), unwrap_layers(from))
                } else if is_copy(from) {
                    format!("{}{}", self.borrowed(value), unwrap_layers(from))
                } else {
                    format!("{}{}", self.borrowed(value), peek_layers(from))
                };
                self.converted_text(present, inner, to)
            }
            (from, Type::Nullable(to, nothing)) => {
                let value = self.expression(value);
                let value = self.converted_text(value, from, to);
                // A `T | null | undefined` is an `Option` inside an `Option`.
                if *nothing == Nothing::Both {
                    format!("Some(Some({value}))")
                } else {
                    format!("Some({value})")
                }
            }
            (from, to) => {
                // Taking a member out only reads the enum.
                let takes_out = members_of(from).is_some() && members_of(to).is_none();
                let value = if takes_out {
                    self.borrowed(value)
                } else {
                    self.expression(value)
                };
                self.converted_text(value, from, to)
            }
        }
    }

    /// `text`, of type `from`, as a `to`. Neither can be `null`.
    pub(crate) fn converted_text(&mut self, text: String, from: &Type, to: &Type) -> String {
        if from == to {
            return text;
        }
        match (members_of(from), members_of(to)) {
            (Some(from), Some(to)) => {
                let source = self.union_type(&from);
                let destination = self.union_type(&to);
                let mut arms = String::new();
                let mut left_over = false;
                for member in &from {
                    let Some(into) = target(member, &to) else {
                        left_over = true;
                        continue;
                    };
                    let value = self.converted_text("value".to_string(), member, into);
                    arms.push_str(&format!(
                        "    {source}::{}(value) => {destination}::{}({value}),\n",
                        variant(member),
                        variant(into)
                    ));
                }
                // The checker has proved that it is none of these.
                if left_over {
                    arms.push_str("    _ => unreachable!(),\n");
                }
                format!("match {text} {{\n{arms}}}")
            }
            (Some(from), None) => {
                // Taking out `to`, or the `i32` that is wanted as a `number`.
                let position = from
                    .iter()
                    .position(|member| member == to)
                    .or_else(|| from.iter().position(|member| *member == Type::I32))
                    .expect("the checker only takes out a member");
                self.used(&from).accessed.insert(position);
                let mut taken = format!("{text}.{}()", accessor(&from[position]));
                if matches!(to, Type::Object(_)) {
                    taken = format!("Rc::clone({taken})");
                }
                self.converted_text(taken, &from[position], to)
            }
            (None, Some(to)) => {
                let name = self.union_type(&to);
                let into = target(from, &to).expect("the checker only puts in a member");
                let value = self.converted_text(text, from, into);
                format!("{name}::{}({value})", variant(into))
            }
            (None, None) if *from == Type::I32 && *to == Type::Number => {
                format!("f64::from({text})")
            }
            // Texts and strings are the same thing in Rust.
            (None, None)
                if matches!(from, Type::String | Type::Text(_))
                    && matches!(to, Type::String | Type::Text(_)) =>
            {
                text
            }
            (None, None) => unreachable!("no other types convert"),
        }
    }

    /// `typeof value === ...` or `value.kind === ...` on a union.
    pub(crate) fn type_check(&mut self, value: &Expr, member: &Type, negated: bool) -> String {
        let (inner, nullable) = match &value.ty {
            Type::Nullable(inner, _) => (&**inner, true),
            other => (other, false),
        };
        let members = members_of(inner).expect("the checker only asks this of a union");
        let name = self.union_type(&members);
        let mut pattern = format!("{name}::{}(_)", variant(member));
        if nullable {
            pattern = format!("Some({pattern})");
        }
        let not = if negated { "!" } else { "" };
        format!("{not}matches!({}, {pattern})", self.borrowed(value))
    }

    /// A union in a template literal.
    pub(crate) fn union_text(&mut self, value: &Expr, members: &[Type]) -> String {
        self.need(Need::Str);
        self.used(members).text = true;
        format!("{}.to_text()", self.borrowed(value))
    }
}
