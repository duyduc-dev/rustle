//! An interface that classes implement or others extend is a Rust trait.
//!
//! A trait is how Rust says "any type that can do these things"; a TypeScript
//! interface is the closest thing. A value of one is an `Rc<dyn Shape>`: a handle
//! to some object, with the calls found at run time. `interface B extends A` is
//! `trait B: A`, which is why a `B` can be used as an `A`.
//!
//! The methods take the handle (`self: Rc<Self>`), as the methods of our classes
//! need it. A method is `__call_x`, a property is read by `__get_x` and written by
//! `__set_x`, so that they never clash with the class's own names.
//!
//! An object literal makes an object of a struct of its own, `__ObjShape`, which
//! implements the trait and everything it extends.

use crate::expressions::variable;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::objects::{any_method, method_name};
use crate::throws::method_key;
use tsrs_checker::typed::{Expr, ExprKind, Type, TypeDecl};

/// What a trait has.
#[derive(Clone)]
pub(crate) struct TraitInfo {
    /// Every member, those of the parents too.
    pub(crate) members: Vec<(String, Type)>,
    pub(crate) parents: Vec<String>,
}

/// What implements a trait.
enum Target<'a> {
    /// A class: its own fields and methods do it.
    Class(&'a TypeDecl),
    /// The struct that an object literal of the interface makes.
    Literal(&'a str),
}

/// The struct that an object literal of this interface makes.
pub(crate) fn literal_struct(interface: &str) -> String {
    format!("__Obj{}", rust_name(interface))
}

impl Generator {
    /// The members that the trait declares itself, not by a parent.
    fn own_members(&self, interface: &str) -> Vec<(String, Type)> {
        let info = &self.traits[interface];
        let inherited = |name: &str| {
            info.parents.iter().any(|parent| {
                self.traits[parent]
                    .members
                    .iter()
                    .any(|(have, _)| have == name)
            })
        };
        info.members
            .iter()
            .filter(|(name, _)| !inherited(name))
            .cloned()
            .collect()
    }

    /// `trait Shape: Parent { ... }`, and the struct for object literals.
    pub(crate) fn trait_declaration(&mut self, declaration: &TypeDecl) {
        self.need(Need::Rc);
        let name = rust_name(&declaration.name);
        let parents: Vec<String> = declaration.parents.iter().map(|p| rust_name(p)).collect();
        let supers = if parents.is_empty() {
            String::new()
        } else {
            format!(": {}", parents.join(" + "))
        };
        self.line(&format!("trait {name}{supers} {{"));
        self.depth += 1;
        for (member, ty) in &self.own_members(&declaration.name) {
            for (head, returns) in self.trait_heads(member, ty) {
                self.line(&format!("{head}{returns};"));
            }
        }
        if self.is_downcast_subject(&declaration.name) {
            self.line(&format!(
                "fn {}(self: Rc<Self>) -> Rc<dyn std::any::Any>;",
                any_method(&declaration.name)
            ));
        }
        self.depth -= 1;
        self.line("}");
        self.literal_struct_declaration(declaration);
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

    /// `struct __ObjShape { ... }`, with an `impl` of the trait and of each trait
    /// it extends.
    fn literal_struct_declaration(&mut self, declaration: &TypeDecl) {
        self.line("");
        self.line(&format!("struct {} {{", literal_struct(&declaration.name)));
        self.depth += 1;
        for field in &declaration.fields {
            let ty = self.type_text(&field.ty);
            let cell = self.field_cell(&declaration.name, &field.ty);
            self.line(&format!("{}: {cell}<{ty}>,", rust_name(&field.name)));
        }
        self.depth -= 1;
        self.line("}");
        let own = declaration.name.clone();
        let mut interfaces = declaration.implements.clone();
        interfaces.push(own.clone());
        for interface in interfaces {
            self.trait_impl(&interface, &Target::Literal(&own));
        }
    }

    /// `fn __call_area(self: Rc<Self>, a0: f64)` and ` -> f64`; for a property,
    /// the getter and the setter.
    fn trait_heads(&mut self, name: &str, ty: &Type) -> Vec<(String, String)> {
        match ty {
            Type::Function { params, returns } => {
                let mut head = format!("fn __call_{name}(self: Rc<Self>");
                for (at, param) in params.iter().enumerate() {
                    head.push_str(&format!(", a{at}: {}", self.type_text(param)));
                }
                head.push(')');
                vec![(head, self.returns_text(returns))]
            }
            other => {
                let text = self.type_text(other);
                vec![
                    (
                        format!("fn __get_{name}(self: Rc<Self>)"),
                        format!(" -> {text}"),
                    ),
                    (
                        format!("fn __set_{name}(self: Rc<Self>, value: {text})"),
                        String::new(),
                    ),
                ]
            }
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
            if self.traits.contains_key(interface) {
                self.trait_impl(interface, &Target::Class(class));
            }
        }
    }

    fn trait_impl(&mut self, interface: &str, target: &Target) {
        let implementor = match target {
            Target::Class(class) => rust_name(&class.name),
            Target::Literal(name) => literal_struct(name),
        };
        self.line("");
        self.line(&format!(
            "impl {} for {implementor} {{",
            rust_name(interface)
        ));
        self.depth += 1;
        for (member, ty) in self.own_members(interface) {
            let heads = self.trait_heads(&member, &ty);
            let bodies = self.trait_bodies(target, &member, &ty);
            for ((head, returns), body) in heads.into_iter().zip(bodies) {
                self.line(&format!("{head}{returns} {{"));
                self.depth += 1;
                self.line(&body);
                self.depth -= 1;
                self.line("}");
            }
        }
        if self.is_downcast_subject(interface) {
            self.line(&format!(
                "fn {}(self: Rc<Self>) -> Rc<dyn std::any::Any> {{ self }}",
                any_method(interface)
            ));
        }
        self.depth -= 1;
        self.line("}");
    }

    /// What each function of one member does: read the field, write it, or call
    /// the method with the arguments it was given.
    fn trait_bodies(&mut self, target: &Target, name: &str, ty: &Type) -> Vec<String> {
        let owner = match target {
            Target::Class(class) => class.name.as_str(),
            Target::Literal(interface) => interface,
        };
        let field = rust_name(name);
        if let Type::Function { params, returns } = ty {
            let args: Vec<String> = (0..params.len()).map(|at| format!("a{at}")).collect();
            return vec![match target {
                // The function the literal holds.
                Target::Literal(_) => format!("(self.{field}.get())({})", args.join(", ")),
                Target::Class(class) => self.method_forward(class, name, returns, &args),
            }];
        }
        // A property that the class gives with a getter and a setter.
        if let Target::Class(class) = target
            && !class.fields.iter().any(|have| have.name == name)
        {
            let read = self.method_forward(class, name, ty, &[]);
            let setter = format!("__set_{name}");
            let write = if class.methods.iter().any(|m| m.name == setter) {
                let call = self.method_forward(class, &setter, &Type::Void, &["value".to_string()]);
                format!("{call};")
            } else {
                format!("let _ = value; unreachable!(\"`{name}` is read-only\");")
            };
            return vec![read, write];
        }
        let getter = match target {
            Target::Literal(_) => format!("self.{field}.get()"),
            Target::Class(class) => {
                // `self` is the handle: a field is read as `this.field` is.
                let this = Expr {
                    ty: Type::Object(class.name.clone()),
                    kind: ExprKind::This,
                };
                let read = Expr {
                    ty: ty.clone(),
                    kind: ExprKind::Field {
                        object: Box::new(this),
                        field: name.to_string(),
                    },
                };
                self.this_is_local = false;
                self.expression(&read)
            }
        };
        let stored = self.stored_type(owner, name);
        let value = self.stored_value(&stored, &variable("value", ty.clone()));
        vec![getter, format!("self.{field}.set({value});")]
    }

    /// `Circle::area(&self, a0)`.
    fn method_forward(
        &mut self,
        class: &TypeDecl,
        name: &str,
        returns: &Type,
        args: &[String],
    ) -> String {
        let mut all = vec!["&self".to_string()];
        all.extend(args.iter().cloned());
        let call = format!(
            "{}::{}({})",
            rust_name(&class.name),
            method_name(name),
            all.join(", ")
        );
        if self.throwers.contains(&method_key(&class.name, name)) {
            // An error cannot leave through an interface yet.
            let value = format!(
                "{call}.unwrap_or_else(|_| panic!(\"an error was thrown by `{name}` through an interface\"))"
            );
            return if *returns == Type::Void {
                format!("{value};")
            } else {
                value
            };
        }
        call
    }
}
