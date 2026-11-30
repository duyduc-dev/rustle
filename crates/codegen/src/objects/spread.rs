//! Object literals with `...`.

use crate::generator::Generator;
use crate::names::rust_name;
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
                            ObjectPart::Spread(_) => true,
                            ObjectPart::Field(written, _) => written == field,
                        });
                        if !replaced {
                            let local = format!("__{number}_{field}");
                            let field = rust_name(field);
                            lines.push(format!("let {local} = {source_name}.{field}.get();"));
                            latest[at] = Some(local);
                        }
                    }
                }
                ObjectPart::Field(field, value) => {
                    let local = format!("__{number}_{field}");
                    // A new function must say which function type it is.
                    let value = self.array_item(value);
                    lines.push(format!("let {local} = {value};"));
                    if let Some(at) = fields.iter().position(|(name, _)| name == field) {
                        latest[at] = Some(local);
                    }
                }
            }
        }
        // The values, now all in locals, make the object.
        let values: Vec<(String, Expr)> = fields
            .iter()
            .zip(latest)
            .map(|((field, ty), local)| {
                let local = local.expect("a spread gives every field");
                let value = Expr {
                    ty: ty.clone(),
                    kind: ExprKind::Variable(local),
                };
                (field.clone(), value)
            })
            .collect();
        lines.push(self.object_value(name, &values));
        format!("{}\n}}", lines.join("\n    "))
    }
}
