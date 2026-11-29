//! Interfaces and classes become structs. Each field has its own cell, so it can
//! be changed through any handle to the object, and no handle ever holds a
//! borrow while other code runs.

use tsrs_checker::typed::{AssignOp, Expr, ExprKind, Function, Type, TypeDecl};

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

/// Values that Rust copies freely go in a `Cell`. Others need the runtime's
/// `Field`.
fn is_copy(ty: &Type) -> bool {
    matches!(ty, Type::Number | Type::I32 | Type::Boolean)
}

impl Generator {
    pub(crate) fn type_declaration(&mut self, declaration: &TypeDecl) {
        self.last_comment_line = 0;
        self.source_comment(declaration.line);
        let name = rust_name(&declaration.name);
        self.line(&format!("struct {name} {{"));
        self.depth += 1;
        for field in &declaration.fields {
            let ty = self.type_text(&field.ty);
            let cell = if is_copy(&field.ty) {
                self.uses_cell = true;
                "Cell"
            } else {
                self.uses_field = true;
                "Field"
            };
            self.line(&format!("{}: {cell}<{ty}>,", rust_name(&field.name)));
        }
        self.depth -= 1;
        self.line("}");

        let Some(constructor) = &declaration.constructor else {
            // An interface has no functions.
            return;
        };
        self.line("");
        self.line(&format!("impl {name} {{"));
        self.depth += 1;
        self.in_constructor = true;
        self.member(constructor, "new", false);
        self.in_constructor = false;
        for method in &declaration.methods {
            self.line("");
            self.member(method, &method_name(&method.name), true);
        }
        self.depth -= 1;
        self.line("}");
    }

    fn member(&mut self, function: &Function, name: &str, takes_self: bool) {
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
                let cell = if is_copy(&value.ty) {
                    self.uses_cell = true;
                    "Cell"
                } else {
                    self.uses_field = true;
                    "Field"
                };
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
