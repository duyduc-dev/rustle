//! Default values of parameters.

use crate::ast::{Function, Stmt, StmtKind};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern};
use oxc_span::GetSpan;
use std::collections::HashMap;

impl Lowerer {
    /// Each default value becomes a function of its own, which a call that
    /// leaves the argument out calls. So it is worked out at each such call, as
    /// in JS. For each parameter, the name of its function.
    pub(crate) fn defaults(
        &mut self,
        params: &js::FormalParameters,
    ) -> Lowered<Vec<Option<String>>> {
        let mut names: Vec<Option<String>> = Vec::new();
        for param in &params.items {
            let name = match &param.initializer {
                Some(value) => Some(self.default_function(params, param, value)?),
                // To leave out the one before, a call would have to pass
                // `undefined`.
                None if names.iter().any(Option::is_some) => {
                    let message = "a parameter without a default value cannot follow one with it";
                    return Err(self.error(param.span, message));
                }
                None => None,
            };
            names.push(name);
        }
        Ok(names)
    }

    fn default_function(
        &mut self,
        params: &js::FormalParameters,
        param: &js::FormalParameter,
        value: &js::Expression,
    ) -> Lowered<String> {
        let Some(annotation) = &param.type_annotation else {
            let message = "a parameter with a default value needs a type annotation";
            return Err(self.error(param.span, message));
        };
        let return_type = self.value_type(&annotation.type_annotation)?;
        let pos = self.position(value.span());
        self.begin_function();
        self.scopes.push(HashMap::new());
        // The parameters hide other things of the same name, as in TS, but
        // none of them has a value here.
        for param in &params.items {
            if let BindingPattern::BindingIdentifier(id) = &param.pattern {
                self.declare(id.name.as_str(), false, id.span)?;
            }
        }
        let value = self.expression(value).map_err(|error| {
            error.with_help(
                "a default value is worked out on its own: it cannot use parameters or `this`",
            )
        })?;
        self.scopes.pop();
        let mut body = std::mem::take(&mut self.copies);
        body.push(Stmt {
            pos,
            kind: StmtKind::Return(Some(value)),
        });
        let name = format!("__default{}", self.default_functions.len());
        self.default_functions.push(Function {
            name: name.clone(),
            exported: false,
            params: Vec::new(),
            return_type,
            body,
            pos,
            reassigned: self.reassigned.clone(),
            captured: self.captured.clone(),
            assigned_by_closures: self.assigned_by_closures.clone(),
        });
        Ok(name)
    }

    /// Forgets what was learned about the variables of the function before.
    pub(crate) fn begin_function(&mut self) {
        self.reassigned.clear();
        self.captured.clear();
        self.assigned_by_closures.clear();
        self.next_id = 0;
        self.copies.clear();
    }
}
