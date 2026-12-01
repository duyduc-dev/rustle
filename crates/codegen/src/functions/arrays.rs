//! Arrays that pass between JavaScript and Rust, in the function JavaScript
//! calls. `__js` copies them, and writes back what the call changes.

use crate::functions::nothing::typescript;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use tsrs_checker::typed::{Access, Function, Type};

/// The array parameters of one function.
pub(crate) struct Lending<'a> {
    /// Each one's `__lent_` variable and item type.
    arrays: Vec<(String, &'a Type)>,
    /// The lines that borrow them, before the call.
    pub(crate) borrow: Vec<String>,
}

impl Lending<'_> {
    /// The lines that give them back, after the call. The last borrowed goes
    /// first, since it may share the copy of an earlier one.
    pub(crate) fn give_back(&self) -> Vec<String> {
        self.arrays
            .iter()
            .rev()
            .map(|(name, _)| format!("{name}.give_back();"))
            .collect()
    }
}

impl Generator {
    pub(crate) fn lending<'a>(&mut self, function: &'a Function) -> Lending<'a> {
        let mut lending = Lending {
            arrays: Vec::new(),
            borrow: Vec::new(),
        };
        for (at, param) in function.params.iter().enumerate() {
            let Type::Array(item, _) = &param.ty else {
                continue;
            };
            // Changes are written back through the first parameter that is given
            // an array, so it needs to if this or a later one may change it.
            let may_change = function.params[at..]
                .iter()
                .any(|later| matches!(&later.ty, Type::Array(same, Access::Full) if same == item));
            self.need(Need::JsRuntime);
            let name = format!("__lent_{}", param.name);
            let value = rust_name(&param.name);
            let item_type = self.type_text(item);
            // The same JavaScript array may be passed twice.
            let alike = references(&lending.arrays, |earlier| earlier == &**item);
            let made = if alike.is_empty() {
                format!("__js::Lent::<{item_type}>::new({value})")
            } else {
                format!("__js::Lent::<{item_type}>::beside({value}, &[{alike}])")
            };
            let apart: String = lending
                .arrays
                .iter()
                .filter(|(_, earlier)| *earlier != &**item)
                .map(|(earlier, _)| format!(".apart_from(&{earlier})"))
                .collect();
            let written = if may_change { ".writing_back()" } else { "" };
            lending
                .borrow
                .push(format!("let {name} = {made}{apart}{written};"));
            lending.arrays.push((name, item));
        }
        lending
    }

    /// Turns the array that `call` gives into what JavaScript receives.
    pub(crate) fn array_result(&mut self, call: &str, item: &Type, lending: &Lending) -> String {
        self.need(Need::JsRuntime);
        let alike = references(&lending.arrays, |lent| lent == item);
        format!("__js::returned({call}, &[{alike}])")
    }

    /// How an array parameter is written, and the argument made from it.
    pub(crate) fn array_param(&mut self, name: &str, ty: &Type) -> (String, String) {
        let declared = format!(
            "#[wasm_bindgen(unchecked_param_type = \"{}\")] {}: JsValue",
            typescript(ty),
            rust_name(name)
        );
        (declared, format!("__lent_{name}.array()"))
    }
}

/// `&a, &b` for the arrays whose item type `wanted` accepts.
fn references(arrays: &[(String, &Type)], wanted: impl Fn(&Type) -> bool) -> String {
    let names: Vec<String> = arrays
        .iter()
        .filter(|(_, item)| wanted(item))
        .map(|(name, _)| format!("&{name}"))
        .collect();
    names.join(", ")
}
