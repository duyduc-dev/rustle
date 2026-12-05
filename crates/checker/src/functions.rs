//! Functions and methods.

use crate::state::Checker;
use crate::statements::always_returns_in;
use crate::typed;
use tsrs_frontend::ast::{self, StmtKind, Type};

impl Checker {
    pub(crate) fn function(&mut self, function: &ast::Function) -> typed::Function {
        self.enter(function);

        self.check_export(function);

        let body = self.block(&function.body);

        if function.return_type == Type::Never
            && !always_returns_in(&self.exhaustive, &function.body)
        {
            let message = format!(
                "function `{}` returns `never`, so every path must end in `throw`",
                function.name
            );
            self.fail::<()>(function.pos, message);
        } else if function.return_type != Type::Void
            && function.return_type != Type::Never
            && !always_returns_in(&self.exhaustive, &function.body)
        {
            let help = self.missing_return_help(&function.body);
            self.fail_with_help::<()>(
                function.pos,
                format!(
                    "function `{}` does not return a value on every path",
                    function.name
                ),
                help,
            );
        }

        typed::Function {
            name: function.name.clone(),
            exported: function.exported,
            params: self.params(&function.params),
            // Written out like `void`: a function that always throws.
            return_type: match function.return_type {
                Type::Never => Type::Void,
                _ => function.return_type.clone(),
            },
            body,
            line: function.pos.line,
        }
    }

    /// JavaScript can pass an exported function only some types.
    fn check_export(&mut self, function: &ast::Function) {
        let returns = &function.return_type;
        let passes = function.params.iter().all(|param| crosses(&param.ty))
            && (*returns == Type::Void || crosses(returns));
        if function.exported && !passes {
            self.fail_with_help::<()>(
                function.pos,
                format!(
                    "exported function `{}` cannot take or return an object, a function, a \
                     union, or an array of anything but numbers, booleans and strings",
                    function.name
                ),
                "exports pass numbers, booleans, strings and arrays of these, and one value may \
                 also be `null` or `undefined`: remove `export`",
            );
        }
        let array = |param: &ast::Param| matches!(param.ty, Type::Array(..));
        if function.exported
            && function
                .params
                .iter()
                .any(|param| param.default.is_some() && array(param))
        {
            self.fail::<()>(
                function.pos,
                format!(
                    "exported function `{}` cannot give an array a default value yet",
                    function.name
                ),
            );
        }
    }

    /// How to give a function a value on every path.
    pub(crate) fn missing_return_help(&self, body: &[ast::Stmt]) -> String {
        let plain = "add a `return` at the end of the function".to_string();
        let Some(StmtKind::Switch { id, .. }) = body.last().map(|last| &last.kind) else {
            return plain;
        };
        match self.unmatched.get(id) {
            Some(tags) => format!(
                "the `switch` has no `case` for {}: add it, or a `return` after the `switch`",
                tags.join(" or ")
            ),
            None => plain,
        }
    }

    pub(crate) fn params(&self, params: &[ast::Param]) -> Vec<typed::Param> {
        params
            .iter()
            .map(|param| {
                let shared = self.shared.contains(&param.id);
                typed::Param {
                    name: param.name.clone(),
                    // In Rust a `never` parameter is a `()`, which nothing reads.
                    ty: match param.ty {
                        Type::Never => Type::Void,
                        _ => param.ty.clone(),
                    },
                    mutable: self.reassigned.contains(&param.id) && !shared,
                    shared,
                    default: param.default.clone(),
                }
            })
            .collect()
    }
}

/// Can a value of this type pass between JavaScript and Rust?
fn crosses(ty: &Type) -> bool {
    let simple = |ty: &Type| matches!(ty, Type::Number | Type::I32 | Type::Boolean | Type::String);
    match ty {
        Type::Array(item, _) => simple(item),
        Type::Nullable(inner, _) => simple(inner) || matches!(**inner, Type::Text(_)),
        other => simple(other) || matches!(other, Type::Text(_)),
    }
}
