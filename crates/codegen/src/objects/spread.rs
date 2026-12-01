//! Object literals with `...`.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::types::is_optional_property;
use tsrs_checker::typed::{Expr, ExprKind, ObjectPart, Type};

impl Generator {
    /// As in JS, each part is worked out where it is written: a `...` reads the
    /// properties there and then, and what is written later replaces them.
    pub(crate) fn spread_object_text(
        &mut self,
        name: &str,
        parts: &[ObjectPart],
        fields: &[(String, Type)],
    ) -> String {
        let optional: Vec<bool> = fields
            .iter()
            .map(|(field, _)| is_optional_property(&self.stored_type(name, field)))
            .collect();
        let mut lines = vec!["{".to_string()];
        // For each field, the local that holds its latest value.
        let mut latest: Vec<Option<String>> = vec![None; fields.len()];
        for (number, part) in parts.iter().enumerate() {
            match part {
                ObjectPart::Spread(source) => {
                    let source_name = format!("__spread{number}");
                    let value = self.expression(source);
                    lines.push(format!("let {source_name} = {value};"));
                    // A property that is written later need not be read.
                    for (at, (field, _)) in fields.iter().enumerate() {
                        let replaced = parts[number + 1..].iter().any(|later| match later {
                            // An optional one may be missing from a later source.
                            ObjectPart::Spread(_) => !optional[at],
                            ObjectPart::Field(written, _) => written == field,
                        });
                        if replaced {
                            continue;
                        }
                        let local = format!("__{number}_{field}");
                        let read = format!("{source_name}.{}.get()", rust_name(field));
                        // Where the source lacks the property, what came before
                        // stays.
                        let read = match &latest[at] {
                            Some(earlier) if optional[at] => format!("{read}.or({earlier})"),
                            _ => read,
                        };
                        lines.push(format!("let {local} = {read};"));
                        latest[at] = Some(local);
                    }
                }
                ObjectPart::Field(field, value) => {
                    let local = format!("__{number}_{field}");
                    // A new function must say which function type it is.
                    let value = self.array_item(value);
                    let at = fields.iter().position(|(name, _)| name == field);
                    let at = at.expect("the checker knows the property");
                    // Writing an optional property makes it be there.
                    let value = if optional[at] {
                        format!("Some({value})")
                    } else {
                        value
                    };
                    lines.push(format!("let {local} = {value};"));
                    latest[at] = Some(local);
                }
            }
        }
        // The values, now all in locals, make the object.
        let values: Vec<(String, Expr)> = fields
            .iter()
            .zip(latest)
            .map(|((field, _), local)| {
                let local = local.expect("a spread gives every field");
                // The local holds the property as it is kept.
                let value = Expr {
                    ty: self.stored_type(name, field),
                    kind: ExprKind::Variable(local),
                };
                (field.clone(), value)
            })
            .collect();
        lines.push(self.object_value(name, &values));
        format!("{}\n}}", lines.join("\n    "))
    }
}
