//! Struct declarations, their cells and freeing.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::recursion::CyclicTypes;
use tsrs_checker::typed::{Expr, ExprKind, Field, Nothing, Type, TypeDecl};

/// The Rust name of a method. A few names must change:
///
/// - `new` would clash with the function that constructs the class.
/// - `into` and `try_into` are methods every Rust value already has, and Rust
///   would pick those over ours.
pub(crate) fn method_name(name: &str) -> String {
    if matches!(name, "new" | "into" | "try_into") {
        format!("__method_{name}")
    } else {
        rust_name(name)
    }
}

impl Generator {
    pub(crate) fn type_declaration(&mut self, declaration: &TypeDecl) {
        self.last_comment_line = 0;
        self.source_comment(declaration.line);
        self.mark(declaration.line);
        if self.traits.contains_key(&declaration.name) {
            self.trait_declaration(declaration);
            return;
        }
        let name = rust_name(&declaration.name);
        self.line(&format!("struct {name} {{"));
        self.depth += 1;
        for field in &declaration.fields {
            self.mark(field.line);
            let ty = self.type_text(&field.ty);
            let cell = self.field_cell(&declaration.name, &field.ty);
            self.line(&format!("{}: {cell}<{ty}>,", rust_name(&field.name)));
        }
        if self.gc_types.contains(&declaration.name) {
            // Where the collector notes it; freeing the object removes the note.
            self.need(Need::Gc);
            self.line("__slot: __rt::Slot,");
        }
        self.depth -= 1;
        self.line("}");
        self.drop_implementation(declaration);
        self.collector_implementations(declaration);

        let Some(constructor) = &declaration.constructor else {
            // An interface has no functions.
            return;
        };
        self.trait_implementations(declaration);
        self.line("");
        self.line(&format!("impl {name} {{"));
        self.depth += 1;
        self.class = Some(declaration.name.clone());
        self.in_constructor = true;
        self.this_is_local = true;
        let owner = &declaration.name;
        self.member(owner, constructor, "new", false);
        self.in_constructor = false;
        self.this_is_local = false;
        for method in &declaration.methods {
            self.line("");
            self.member(owner, method, &method_name(&method.name), true);
        }
        if let Some(base) = &declaration.error {
            self.error_conversion(declaration, base);
        }
        self.depth -= 1;
        self.line("}");
    }

    /// What holds a field of this type in the struct `owner`.
    pub(crate) fn field_cell(&mut self, owner: &str, ty: &Type) -> &'static str {
        if matches!(ty, Type::Tagged(_)) && self.cyclic_types.continues_chain(owner, ty) {
            self.need(Need::Chained);
            return "Chained";
        }
        self.cell_kind(ty)
    }

    /// Rust frees an object's fields as part of freeing the object, so a long
    /// chain would be freed by deeply nested calls and overflow the stack. These
    /// types hand the fields that can continue a chain to the runtime instead.
    pub(crate) fn drop_implementation(&mut self, declaration: &TypeDecl) {
        let owner = &declaration.name;
        let chained: Vec<&Field> = declaration
            .fields
            .iter()
            // A union field in a chain frees itself, being a `Chained`.
            .filter(|field| !matches!(field.ty, Type::Tagged(_)))
            .filter(|field| self.cyclic_types.continues_chain(owner, &field.ty))
            .collect();
        if chained.is_empty() {
            return;
        }
        self.line("");
        self.line(&format!("impl Drop for {} {{", rust_name(owner)));
        self.depth += 1;
        self.line("// Runs when the object is freed.");
        self.line("fn drop(&mut self) {");
        self.depth += 1;
        match chained.as_slice() {
            // An ordinary linked list can be freed with a loop, which is faster.
            [link] if CyclicTypes::is_self_link(owner, &link.ty) => {
                let chain_link = link;
                self.need(Need::Rc);
                let link = rust_name(&link.name);
                self.line("// Take the chain apart one link at a time, for as long as");
                self.line("// nothing else is holding the next one.");
                // A `T | null | undefined` link has an `Option` inside its `Option`.
                let flat = if matches!(chain_link.ty, Type::Nullable(_, Nothing::Both)) {
                    ".flatten()"
                } else {
                    ""
                };
                self.line(&format!("let mut next = self.{link}.take(){flat};"));
                self.line("while let Some(object) = next {");
                self.depth += 1;
                self.line(&format!(
                    "next = Rc::into_inner(object).and_then(|mut object| object.{link}.take(){flat});"
                ));
                self.depth -= 1;
                self.line("}");
            }
            fields => {
                for field in fields {
                    let field = rust_name(&field.name);
                    self.line(&format!("__rt::release(self.{field}.take());"));
                }
            }
        }
        self.depth -= 1;
        self.line("}");
        self.depth -= 1;
        self.line("}");
    }
}

impl Generator {
    /// `__to_error`: the `Error` that holds this object, which `throw` throws. Its
    /// `name` and `message` are those of the object when it is thrown.
    fn error_conversion(&mut self, declaration: &TypeDecl, base: &str) {
        self.need(Need::Error);
        let this = Expr {
            ty: Type::Object(declaration.name.clone()),
            kind: ExprKind::This,
        };
        let mut read = |field: &str| {
            let field = Expr {
                ty: Type::String,
                kind: ExprKind::Field {
                    object: Box::new(this.clone()),
                    field: field.to_string(),
                },
            };
            self.expression(&field)
        };
        let name = read("name");
        let message = read("message");
        self.line("");
        self.line("fn __to_error(self: &Rc<Self>) -> Error {");
        self.depth += 1;
        self.line(&format!(
            "Error::from_object({base:?}, {name}, {message}, self.clone())"
        ));
        self.depth -= 1;
        self.line("}");
    }
}
