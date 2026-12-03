//! `new Box(1)`: a generic class made without its types written.
//!
//! As for a call of a generic function, the types come from the arguments, which
//! the constructor's parameters are matched against, or else from the type that is
//! wanted (`const b: Box<number[]> = new Box([])`). Then it is `new Box<number>(1)`.

use super::generics::Found;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    pub(crate) fn new_generic(
        &mut self,
        pos: Pos,
        class: &str,
        args: &[ast::Expr],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let declaration = self.generic_types.declaration(class)?.clone();
        let wanted = &declaration.type_params;
        let mut found = Found::new();
        // The type that is wanted may already say it.
        if let Some(Type::Object(copy)) = expected
            && let Some((from, types)) = self.generic_types.made_from(copy)
            && from == class
        {
            found.extend(wanted.iter().cloned().zip(types.iter().cloned()));
        }
        let constructor = declaration.constructor.clone();
        let params = constructor.as_ref().map_or(0, |c| c.params.len());
        if args.len() != params {
            self.wrong_argument_count(pos, class, params, args.len());
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        if let (Some(constructor), true) = (&constructor, found.len() < wanted.len()) {
            self.infer(class, constructor, args, &mut found)?;
        }
        let mut types = Vec::new();
        for name in wanted {
            let Some(ty) = found.get(name) else {
                let message = format!("cannot tell the type `{name}` of `{class}`");
                let help = format!("write it out, as `new {class}<number>(...)`");
                return self.fail_with_help(pos, message, help);
            };
            types.push(ty.clone());
        }
        let Type::Object(copy) = self
            .generic_types
            .normalize(&Type::Applied(class.to_string(), types))
        else {
            unreachable!("a generic class with all its types is a class");
        };
        self.adopt_new_types();
        self.new_object(pos, &copy, args)
    }
}
