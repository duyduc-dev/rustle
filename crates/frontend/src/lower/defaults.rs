//! Default values of parameters.

use crate::ast::{Expr, ExprKind, Function, Stmt, StmtKind, Type};
use crate::lower::{Lowered, Lowerer};
use crate::statements::bound_names;
use oxc_ast::ast as js;
use oxc_span::GetSpan;
use std::collections::HashMap;

/// The type that TS gives a parameter from a plain default: `b = 2` is a `number`.
pub(crate) fn literal_default_type(param: &js::FormalParameter) -> Option<Type> {
    if param.type_annotation.is_some() {
        return None;
    }
    match param.initializer.as_ref()?.without_parentheses() {
        js::Expression::NumericLiteral(_) => Some(Type::Number),
        js::Expression::UnaryExpression(unary)
            if unary.operator == js::UnaryOperator::UnaryNegation
                && matches!(unary.argument, js::Expression::NumericLiteral(_)) =>
        {
            Some(Type::Number)
        }
        js::Expression::StringLiteral(_) => Some(Type::String),
        js::Expression::TemplateLiteral(text) if text.expressions.is_empty() => Some(Type::String),
        js::Expression::BooleanLiteral(_) => Some(Type::Boolean),
        _ => None,
    }
}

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
                Some(value) => Some(self.default_function(params, param, Some(value))?),
                // Left out, a `?` parameter is `undefined`.
                None if param.optional => Some(self.default_function(params, param, None)?),
                // To leave out the one before, a call would have to leave out
                // this one.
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
        value: Option<&js::Expression>,
    ) -> Lowered<String> {
        let return_type = match (&param.type_annotation, literal_default_type(param)) {
            (Some(annotation), _) if param.optional => {
                self.optional_type(&annotation.type_annotation)?
            }
            (Some(annotation), _) => self.value_type(&annotation.type_annotation)?,
            (None, Some(ty)) => ty,
            (None, None) => {
                let message = "a parameter with a default value needs a type annotation";
                return Err(self.error(param.span, message));
            }
        };
        let pos = self.position(value.map_or(param.span, GetSpan::span));
        self.begin_function();
        self.scopes.push(HashMap::new());
        // The parameters hide other things of the same name, as in TS, but
        // none of them has a value here.
        for param in &params.items {
            for id in bound_names(&param.pattern) {
                self.declare(id.name.as_str(), false, id.span)?;
            }
        }
        let value = match value {
            Some(value) => self.expression(value).map_err(|error| {
                error.with_help(
                    "a default value is worked out on its own: it cannot use parameters or `this`",
                )
            })?,
            None => Expr {
                pos,
                kind: ExprKind::Undefined,
            },
        };
        self.scopes.pop();
        let mut body = std::mem::take(&mut self.copies);
        body.push(Stmt {
            pos,
            kind: StmtKind::Return(Some(value)),
        });
        let name = format!("__default{}", self.default_functions.len());
        self.default_functions.push(Function {
            name: name.clone(),
            type_params: Vec::new(),
            bounds: Vec::new(),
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
        self.next_id = self.first_id;
        self.copies.clear();
    }
}
