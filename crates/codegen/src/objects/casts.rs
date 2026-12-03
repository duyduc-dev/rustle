//! `value instanceof Class` for a value of an interface or a base class.
//!
//! A value of an interface is an `Rc<dyn Trait>`, which has forgotten which class
//! it is. Each such trait gets one more method, `__any_Trait`, that hands the same
//! object back as `Rc<dyn Any>`; Rust's `downcast` then asks that for a concrete
//! class, as JS asks a prototype (compare `a.constructor === Dog`, but also true
//! for a class that extends `Dog`). One small function per pair does the asking.

use crate::generator::Generator;
use crate::names::rust_name;
use tsrs_checker::typed::{Expr, Type};

/// The name of the function that checks an interface for a class.
fn cast_name(interface: &str, class: &str) -> String {
    format!("__cast_{}_{}", rust_name(interface), rust_name(class))
}

/// The method that gives a trait object back as `Rc<dyn Any>`.
pub(crate) fn any_method(interface: &str) -> String {
    format!("__any_{}", rust_name(interface))
}

/// The interface behind a value, if it is not `null`.
fn subject(ty: &Type) -> (&Type, bool) {
    match ty {
        Type::Nullable(inner, _) => (inner, true),
        other => (other, false),
    }
}

impl Generator {
    /// Does the trait need `__any_Trait`?
    pub(crate) fn is_downcast_subject(&self, interface: &str) -> bool {
        self.casts.iter().any(|(subject, _)| subject == interface)
    }

    /// `__cast_Animal_Dog(&a).is_some()`
    pub(crate) fn is_instance_text(&mut self, value: &Expr, class: &str) -> String {
        // An `Error` that holds an object of the class?
        if value.ty == Type::Error {
            return format!(
                "{}.downcast::<{}>().is_some()",
                self.borrowed(value),
                rust_name(class)
            );
        }
        let (Type::Object(interface), nullable) = subject(&value.ty) else {
            unreachable!("the checker allows only interfaces");
        };
        let cast = cast_name(interface, class);
        if nullable {
            let value = self.borrowed(value);
            format!("{value}.as_ref().is_some_and(|value| {cast}(value).is_some())")
        } else {
            format!("{cast}({}).is_some()", self.lent(value))
        }
    }

    /// The object as the class that a check has shown it to be.
    pub(crate) fn downcast_text(&mut self, value: &Expr, to: &Type) -> String {
        if let (Type::Error, Type::Object(class)) = (&value.ty, to) {
            return format!(
                "{}.downcast::<{}>().unwrap()",
                self.borrowed(value),
                rust_name(class)
            );
        }
        let (Type::Object(interface), nullable) = subject(&value.ty) else {
            unreachable!("the checker allows only interfaces");
        };
        let Type::Object(class) = to else {
            unreachable!("a downcast is to a class");
        };
        let cast = cast_name(interface, class);
        if nullable {
            format!(
                "{cast}({}.as_ref().unwrap()).unwrap()",
                self.borrowed(value)
            )
        } else {
            format!("{cast}({}).unwrap()", self.lent(value))
        }
    }

    /// The functions that each check calls.
    pub(crate) fn cast_functions(&mut self) {
        for (interface, class) in self.casts.clone() {
            let from = self.type_text(&Type::Object(interface.clone()));
            let to = self.type_text(&Type::Object(class.clone()));
            let classes = self
                .implementors
                .get(&class)
                .cloned()
                .unwrap_or_else(|| vec![class.clone()]);
            let any = any_method(&interface);
            self.line("");
            self.line(&format!(
                "fn {}(value: &{from}) -> Option<{to}> {{",
                cast_name(&interface, &class)
            ));
            self.depth += 1;
            self.line(&format!("let any = Rc::clone(value).{any}();"));
            for found in classes {
                self.line(&format!(
                    "let any = match any.downcast::<{}>() {{ Ok(found) => return Some(found), Err(any) => any }};",
                    rust_name(&found)
                ));
            }
            self.line("let _ = any;");
            self.line("None");
            self.depth -= 1;
            self.line("}");
        }
    }
}
