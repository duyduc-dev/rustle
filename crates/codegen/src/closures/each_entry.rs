//! `forEach` of maps and sets.

use crate::generator::Generator;
use crate::names::rust_name;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    /// `map.forEach(callback)`. The runtime passes a value and its key, a set the
    /// item twice. The callback may want only the first.
    pub(crate) fn each_entry_text(&mut self, object: &Expr, callback: &Expr) -> String {
        let passed: [Type; 2] = match &object.ty {
            Type::Map(key, value) => [(**value).clone(), (**key).clone()],
            Type::Set(item) => [(**item).clone(), (**item).clone()],
            _ => unreachable!("only maps and sets come here"),
        };
        if let ExprKind::Arrow(arrow) = &callback.kind {
            let mut params = self.arrow_parameters(arrow);
            for ty in passed.iter().skip(params.len()) {
                params.push(format!("_: {}", self.type_text(ty)));
            }
            let closure = self.closure_text(arrow, "", &params, None);
            return format!("{}.for_each({closure})", self.borrowed(object));
        }
        let Type::Function { params, .. } = &callback.ty else {
            unreachable!("the checker only accepts functions here");
        };
        let names = ["__value", "__key"];
        let taken: Vec<String> = names
            .iter()
            .zip(&passed)
            .map(|(name, ty)| format!("{name}: {}", self.type_text(ty)))
            .collect();
        let used = names[..params.len()].join(", ");
        let taken = taken.join(", ");
        // A known function can be named inside the closure.
        let direct = match &callback.kind {
            ExprKind::FunctionRef(function) => Some(self.function_path(function)),
            ExprKind::Variable(variable) => Some(rust_name(variable)),
            _ => None,
        };
        if let Some(function) = direct {
            let object = self.borrowed(object);
            return format!("{object}.for_each(|{taken}| {function}({used}))");
        }
        // In the order JS evaluates them: the map, then the function.
        let indented = |text: String| text.replace('\n', "\n    ");
        let object = indented(self.expression(object));
        let callback = indented(self.expression(callback));
        format!(
            "{{\n    let __map = {object};\n    let __callback = {callback};\n    \
             __map.for_each(|{taken}| __callback({used}))\n}}"
        )
    }
}
