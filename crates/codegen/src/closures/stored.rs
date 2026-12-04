//! Arrow functions used as values.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::recursion::holds_functions;
use crate::types::is_copy;
use tsrs_checker::typed::{Arrow, Expr, ExprKind, Type};

/// The stack check analysis knows each arrow function by this name.
pub(crate) fn arrow_key(arrow: &Arrow) -> String {
    format!("arrow#{}", arrow.id)
}

impl Generator {
    /// An arrow function used as a value.
    pub(crate) fn stored_arrow(&mut self, arrow: &Arrow) -> String {
        self.need(Need::Rc);
        // A `move` closure takes ownership of what it uses. Give it its own
        // handles, so the originals stay usable. Numbers and booleans are copied.
        let mut prelude = Vec::new();
        // The elements a listener holds are held weakly, and made strong again
        // each time it runs.
        let weak = match self.weak_arrow.take() {
            Some((id, names)) if id == arrow.id => names,
            other => {
                self.weak_arrow = other;
                Vec::new()
            }
        };
        let mut upgrades = Vec::new();
        for capture in &arrow.captures {
            let name = rust_name(&capture.name);
            // A local function that is only called holds itself weakly: held
            // strongly it would be a cycle, never freed. Its variable lives as long
            // as anything that can call it.
            if arrow.weak_self.as_deref() == Some(capture.name.as_str()) && capture.shared {
                prelude.push(format!("let {name} = Rc::downgrade(&{name});"));
                upgrades.push(format!(
                    "let {name} = {name}.upgrade().expect(\"a local function outlived its variable\");"
                ));
                continue;
            }
            if weak.contains(&name) {
                prelude.push(format!("let {name} = {name}.downgrade();"));
                upgrades.push(format!("let {name} = {name}.upgrade();"));
                continue;
            }
            let counted =
                capture.shared || matches!(capture.ty, Type::Object(_) | Type::Function { .. });
            let handle = if counted {
                format!("Rc::clone(&{name})")
            } else if !is_copy(&capture.ty) {
                format!("{name}.clone()")
            } else {
                continue;
            };
            let handle = self.captured(&capture.ty, handle);
            prelude.push(format!("let {name} = {handle};"));
        }
        if arrow.uses_this {
            let this = Expr {
                // Only the kind matters here.
                ty: Type::Void,
                kind: ExprKind::This,
            };
            let this = self.reference(&this);
            let class = self.class.clone().expect("`this` is only used in a class");
            let this = self.captured(&Type::Object(class), format!("Rc::clone({this})"));
            prelude.push(format!("let this = {this};"));
        }

        let outer_this = self.this_is_local;
        self.this_is_local = true;
        let params = self.arrow_parameters(arrow);
        self.closure_preamble = upgrades;
        let closure = self.closure_text(arrow, "move ", &params, None);
        self.this_is_local = outer_this;

        if prelude.is_empty() {
            return format!("Rc::new({closure})");
        }
        // A block: the handles exist only for this closure to take.
        let mut block = String::from("{\n");
        for line in prelude {
            block.push_str(&format!("    {line}\n"));
        }
        block.push_str("    Rc::new(");
        block.push_str(&closure.replace('\n', "\n    "));
        block.push_str(")\n}");
        block
    }

    /// What a closure takes with it. A value that can lead to more closures is
    /// wrapped, so that freeing a long chain of them does not overflow the stack.
    pub(crate) fn captured(&mut self, ty: &Type, handle: String) -> String {
        if !holds_functions(ty, &self.holding_functions) {
            return handle;
        }
        self.need(Need::Captured);
        format!("Captured::new({handle})")
    }
}
