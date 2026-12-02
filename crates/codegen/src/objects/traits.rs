//! An interface that classes implement is a Rust trait; each class gets an `impl`.
//!
//! A trait is how Rust says "any type that can do these things". It is like a
//! TypeScript interface, and a value of one is an `Rc<dyn Shape>`: a handle to some
//! class instance, with the calls found at run time. The methods take the handle
//! (`self: Rc<Self>`), as the methods of our classes need it, and are named
//! `__call_x` for a method and `__get_x` for a property, so that they never
//! clash with the class's own.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::objects::method_name;
use crate::throws::method_key;
use tsrs_checker::typed::{Expr, ExprKind, Type, TypeDecl};

impl Generator {
    /// `trait Shape { ... }`, in place of the struct that other interfaces get.
    pub(crate) fn trait_declaration(&mut self, declaration: &TypeDecl) {
        self.need(Need::Rc);
        let name = rust_name(&declaration.name);
        self.line(&format!("trait {name} {{"));
        self.depth += 1;
        let members: Vec<(String, Type)> = declaration
            .fields
            .iter()
            .map(|field| (field.name.clone(), field.ty.clone()))
            .collect();
        for (member, ty) in &members {
            let (head, returns) = self.trait_head(member, ty);
            self.line(&format!("{head}{returns};"));
        }
        self.depth -= 1;
        self.line("}");
        // The collector does not follow what a trait object holds, so a cycle that
        // goes through one is kept, never freed by mistake.
        if !self.gc_types.is_empty() {
            self.need(Need::Gc);
            self.line("");
            self.line(&format!("impl __rt::Trace for Rc<dyn {name}> {{"));
            self.line("    fn trace(&self, _: &mut dyn __rt::Visit) {}");
            self.line("}");
        }
    }

    /// `fn __call_area(self: Rc<Self>, a0: f64)` and ` -> f64`.
    fn trait_head(&mut self, name: &str, ty: &Type) -> (String, String) {
        match ty {
            Type::Function { params, returns } => {
                let mut head = format!("fn __call_{name}(self: Rc<Self>");
                for (at, param) in params.iter().enumerate() {
                    head.push_str(&format!(", a{at}: {}", self.type_text(param)));
                }
                head.push(')');
                (head, self.returns_text(returns))
            }
            other => (
                format!("fn __get_{name}(self: Rc<Self>)"),
                format!(" -> {}", self.type_text(other)),
            ),
        }
    }

    fn returns_text(&mut self, returns: &Type) -> String {
        match returns {
            Type::Void => String::new(),
            other => format!(" -> {}", self.type_text(other)),
        }
    }

    /// `impl Shape for Circle { ... }`, for each interface a class implements.
    pub(crate) fn trait_implementations(&mut self, class: &TypeDecl) {
        for interface in &class.implements {
            let Some(members) = self.traits.get(interface).cloned() else {
                continue;
            };
            self.line("");
            self.line(&format!(
                "impl {} for {} {{",
                rust_name(interface),
                rust_name(&class.name)
            ));
            self.depth += 1;
            for (member, ty) in &members {
                let (head, returns) = self.trait_head(member, ty);
                self.line(&format!("{head}{returns} {{"));
                self.depth += 1;
                let body = self.trait_body(class, member, ty);
                self.line(&body);
                self.depth -= 1;
                self.line("}");
            }
            self.depth -= 1;
            self.line("}");
        }
    }

    /// What one member of the trait does for this class: read the field, or call
    /// the method with the arguments it was given.
    fn trait_body(&mut self, class: &TypeDecl, name: &str, ty: &Type) -> String {
        let Type::Function { params, returns } = ty else {
            // `self` is the handle: a field is read as `this.field` is.
            let object = Expr {
                ty: Type::Object(class.name.clone()),
                kind: ExprKind::This,
            };
            let read = Expr {
                ty: ty.clone(),
                kind: ExprKind::Field {
                    object: Box::new(object),
                    field: name.to_string(),
                },
            };
            self.this_is_local = false;
            return self.expression(&read);
        };
        let args: Vec<String> = (0..params.len()).map(|at| format!(", a{at}")).collect();
        let call = format!(
            "{}::{}(&self{})",
            rust_name(&class.name),
            method_name(name),
            args.concat()
        );
        if self.throwers.contains(&method_key(&class.name, name)) {
            // An error cannot leave through an interface yet.
            let value = format!(
                "{call}.unwrap_or_else(|_| panic!(\"an error was thrown by `{}` through an interface\"))",
                name
            );
            return if **returns == Type::Void {
                format!("{value};")
            } else {
                value
            };
        }
        call
    }
}
