//! The checks that `JSON.parse` makes on the host's value before it is turned into
//! a Rust one, for the types whose Rust form allows more than they do: a text that
//! must be one of a few (`"on" | "off"`) and an enum are both a plain `Str` or
//! `i32` once made.

use crate::generator::Generator;
use tsrs_checker::typed::{EnumValue, Type};

impl Generator {
    /// A closure that checks a value of this type, or `None` if the Rust type says
    /// all there is to say. An object has its own `FromJson`, which checks its
    /// properties in the same way.
    pub(crate) fn json_check(&self, ty: &Type) -> Option<String> {
        let nested = |inner: &Type, helper: &str| {
            let check = self.json_check(inner)?;
            Some(format!("&|v| __console::{helper}(v, {check})"))
        };
        match ty {
            Type::Text(texts) => Some(format!(
                "&|v| __console::check_texts(v, &[{}])",
                texts
                    .iter()
                    .map(|text| format!("{text:?}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Type::Enum(name) => {
                let declared = self.enums.get(name)?;
                let values: Vec<String> = declared
                    .members
                    .iter()
                    .map(|member| match &member.value {
                        EnumValue::Number(number) => number.to_string(),
                        EnumValue::Text(text) => format!("{text:?}"),
                    })
                    .collect();
                let helper = if declared.text {
                    "check_texts"
                } else {
                    "check_numbers"
                };
                Some(format!(
                    "&|v| __console::{helper}(v, &[{}])",
                    values.join(", ")
                ))
            }
            Type::Array(inner, _) => nested(inner, "check_each"),
            Type::Nullable(inner, _) => nested(inner, "check_some"),
            Type::Record(inner, _) => nested(inner, "check_values"),
            Type::Tuple(items) => {
                let checks: Vec<Option<String>> =
                    items.iter().map(|item| self.json_check(item)).collect();
                if checks.iter().all(Option::is_none) {
                    return None;
                }
                let checks: Vec<String> = checks
                    .into_iter()
                    .map(|check| check.unwrap_or_else(|| "&|_| Ok(())".to_string()))
                    .collect();
                Some(format!(
                    "&|v| __console::check_items(v, &[{}])",
                    checks.join(", ")
                ))
            }
            _ => None,
        }
    }
}
