//! `forEach` of maps and sets.

use crate::closures::Context;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, ArrayMethod};
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `object.forEach(callback)`, where the callback takes a value and may take
    /// its key too. A set passes each item as both.
    pub(crate) fn each_entry(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        value: Type,
        key: Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        self.argument_range(pos, "forEach", args.len(), 1, 1)?;
        let both = [value.clone(), key.clone()];
        let context = Context {
            params: both.to_vec(),
            returns: Some(Type::Void),
        };
        let callback = self.callback(&args[0], context)?;
        let fits = matches!(&callback.ty, Type::Function { params, .. }
            if !params.is_empty() && params.len() <= 2 && params[..] == both[..params.len()]);
        if !fits {
            let (value, key) = (type_name(&value), type_name(&key));
            let message = format!(
                "the callback of `forEach` should take a `{value}`, and then may take a `{key}`, \
                 found `{}`",
                type_name(&callback.ty)
            );
            return self.fail(args[0].pos, message);
        }
        Some(typed::Expr {
            ty: Type::Void,
            kind: typed::ExprKind::ArrayCall {
                object: Box::new(object),
                method: ArrayMethod::EachEntry,
                callback: Box::new(callback),
                index: None,
                initial: None,
                with_array: false,
            },
        })
    }
}
