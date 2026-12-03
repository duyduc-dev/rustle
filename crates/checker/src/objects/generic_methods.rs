//! Calls of methods that have type parameters of their own.
//!
//! As for a generic function, such a method is never checked as written. A call
//! works out the types from its arguments and asks for a copy of the method with
//! them in it, under a name of its own (`map__string`), added to the class. That
//! copy is checked like any other method.

use crate::expressions::{Found, mangled};
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos};

impl Checker {
    pub(crate) fn generic_method_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        owner: &str,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let generic = self.types[owner].generic_methods[method].clone();
        if generic.private && self.class.as_deref() != Some(owner) {
            return self.fail(pos, format!("`{method}` is private to `{owner}`"));
        }
        let function = &generic.function;
        if args.len() != function.params.len() {
            self.wrong_argument_count(pos, method, function.params.len(), args.len());
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        let mut found = Found::new();
        self.infer(method, function, args, &mut found)?;
        let mut types = Vec::new();
        for name in &function.type_params {
            let Some(ty) = found.get(name) else {
                let message = format!("cannot tell the type `{name}` of `{method}`");
                let help = "an argument must have it, as the item of an array does";
                return self.fail_with_help(pos, message, help);
            };
            types.push(ty.clone());
        }
        let parts: Vec<String> = types.iter().map(|ty| mangled(&type_name(ty))).collect();
        let name = format!("{method}__{}", parts.join("__"));
        if !self.types[owner].methods.contains_key(&name) {
            let mut copy = ast::instance(function, name.clone(), &found);
            self.generic_types.function(&mut copy);
            self.adopt_new_types();
            let info = crate::objects::MethodInfo {
                private: generic.private,
                signature: crate::objects::signature_of(&copy),
            };
            let owner_info = self.types.get_mut(owner).expect("the class exists");
            owner_info.methods.insert(name.clone(), info);
            let made = ast::Method {
                function: copy,
                ..generic.clone()
            };
            self.pending_methods.push((owner.to_string(), made));
        }
        self.own_method_call(pos, object, owner, &name, args)
    }
}
