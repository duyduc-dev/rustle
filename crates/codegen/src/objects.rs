//! Interfaces and classes become structs. Each field has its own cell, so it can
//! be changed through any handle to the object, and no handle ever holds a
//! borrow while other code runs.

use tsrs_checker::typed::{AssignOp, Expr, ExprKind, Field, Function, Type, TypeDecl};

use crate::recursion::CyclicTypes;

use crate::{Generator, binary_op, combine, has_effects, rust_name, variable};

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
        let name = rust_name(&declaration.name);
        self.line(&format!("struct {name} {{"));
        self.depth += 1;
        for field in &declaration.fields {
            self.mark(field.line);
            let ty = self.type_text(&field.ty);
            let cell = self.field_cell(&declaration.name, &field.ty);
            self.line(&format!("{}: {cell}<{ty}>,", rust_name(&field.name)));
        }
        self.depth -= 1;
        self.line("}");
        self.drop_implementation(declaration);

        let Some(constructor) = &declaration.constructor else {
            // An interface has no functions.
            return;
        };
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
        self.depth -= 1;
        self.line("}");
    }

    /// What holds a field of this type in the struct `owner`.
    fn field_cell(&mut self, owner: &str, ty: &Type) -> &'static str {
        if matches!(ty, Type::Tagged(_)) && self.cyclic_types.continues_chain(owner, ty) {
            self.uses_chained = true;
            return "Chained";
        }
        self.cell_kind(ty)
    }

    /// Rust frees an object's fields as part of freeing the object, so a long
    /// chain would be freed by deeply nested calls and overflow the stack. These
    /// types hand the fields that can continue a chain to the runtime instead.
    fn drop_implementation(&mut self, declaration: &TypeDecl) {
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
                self.uses_rc = true;
                let link = rust_name(&link.name);
                self.line("// Take the chain apart one link at a time, for as long as");
                self.line("// nothing else is holding the next one.");
                self.line(&format!("let mut next = self.{link}.take();"));
                self.line("while let Some(object) = next {");
                self.depth += 1;
                self.line(&format!(
                    "next = Rc::into_inner(object).and_then(|mut object| object.{link}.take());"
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

    fn member(&mut self, owner: &str, function: &Function, name: &str, takes_self: bool) {
        self.loop_count = 0;
        self.last_comment_line = 0;
        self.source_comment(function.line);
        self.mark(function.line);
        let mut params = self.parameters(function);
        if takes_self {
            self.uses_rc = true;
            // `self` is the handle itself, so a method can hand out `this`.
            params.insert(0, "self: &Rc<Self>".to_string());
        }
        let returns = self.type_text(&function.return_type);
        self.signature(false, name, &params, &function.return_type, &returns);
        self.stack_check(&format!("{owner}.{}", function.name));
        self.share_parameters(&function.params);
        self.block(&function.body);
        self.line("}");
    }

    /// `Rc::new(Name { field: Cell::new(value), ... })`. The fields are evaluated
    /// in the order written, as in JS.
    pub(crate) fn object_value(&mut self, name: &str, fields: &[(String, Expr)]) -> String {
        self.uses_rc = true;
        let fields: Vec<String> = fields
            .iter()
            .map(|(field, value)| {
                let cell = self.field_cell(name, &value.ty);
                let value = self.expression(value);
                format!("{}: {cell}::new({value})", rust_name(field))
            })
            .collect();
        let name = rust_name(name);
        if fields.is_empty() {
            format!("Rc::new({name} {{}})")
        } else {
            format!("Rc::new({name} {{ {} }})", fields.join(", "))
        }
    }

    pub(crate) fn field_assignment(
        &mut self,
        object: &Expr,
        field: &str,
        op: AssignOp,
        value: &Expr,
    ) {
        let target = rust_name(field);
        let Some(op) = binary_op(op) else {
            let object = self.borrowed(object);
            let value = self.expression(value);
            self.line(&format!("{object}.{target}.set({value});"));
            return;
        };
        let read = |object: Expr| Expr {
            ty: value.ty.clone(),
            kind: ExprKind::Field {
                object: Box::new(object),
                field: field.to_string(),
            },
        };
        // `o.f += v` reads the field, then evaluates `v`, then writes. If either
        // side calls a function, name the parts so each is evaluated once.
        if !has_effects(object) && !has_effects(value) {
            let new = combine(op, read(object.clone()), value.clone());
            let object = self.borrowed(object);
            let new = self.expression(&new);
            self.line(&format!("{object}.{target}.set({new});"));
            return;
        }
        self.line("{");
        self.depth += 1;
        let held = variable("__object", object.ty.clone());
        let object = self.expression(object);
        self.line(&format!("let __object = {object};"));
        let current = self.expression(&read(held));
        self.line(&format!("let __old = {current};"));
        let new = combine(op, variable("__old", value.ty.clone()), value.clone());
        let new = self.expression(&new);
        self.line(&format!("__object.{target}.set({new});"));
        self.depth -= 1;
        self.line("}");
    }
}
