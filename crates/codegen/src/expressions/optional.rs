//! `?.`, which becomes a method of `Option`.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, Type};

impl Generator {
    pub(crate) fn optional_text(&mut self, object: &Expr, name: &str, body: &Expr) -> String {
        let Type::Nullable(inner, _) = &object.ty else {
            unreachable!("the checker requires a value that may be null");
        };
        let object = self.expression(object);
        // Nothing comes back, so this is an `if`.
        if body.ty == Type::Void {
            let body = self.expression(body).replace('\n', "\n    ");
            return format!("if let Some({name}) = {object} {{\n    {body};\n}}");
        }
        // `map` runs the closure only on a value. `and_then` also does, for a
        // closure that may itself give `None`.
        let method = match body.ty {
            Type::Nullable(..) => "and_then",
            _ => "map",
        };
        let inner = self.type_text(inner);
        let body = self.expression(body);
        format!("{object}.{method}(|{name}: {inner}| {body})")
    }
}
