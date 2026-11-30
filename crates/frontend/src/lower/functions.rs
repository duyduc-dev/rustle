//! Functions, methods and their parameters.

use crate::ast::Function;
use crate::ast::Param;
use crate::ast::Type;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, BindingPattern};
use std::collections::HashMap;

/// What kind of function is being lowered.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FunctionKind {
    Plain,
    Method,
    Constructor,
}

impl Lowerer {
    pub(crate) fn function(
        &mut self,
        node: &js::Function,
        name: String,
        exported: bool,
        kind: FunctionKind,
    ) -> Lowered<Function> {
        let unsupported = if node.r#async {
            Some("async functions are not supported yet")
        } else if node.generator {
            Some("generator functions are not supported")
        } else if node.declare {
            Some("`declare` is not supported")
        } else if node.type_parameters.is_some() {
            Some("generic functions are not supported yet")
        } else if node.this_param.is_some() {
            Some("`this` parameters are not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(node.span, message));
        }

        let pos = self.position(node.id.as_ref().map_or(node.span, |id| id.span));
        let Some(body) = &node.body else {
            return Err(self.error(node.span, format!("function `{name}` needs a body")));
        };
        if let Some(directive) = body.directives.first() {
            return Err(self.error(directive.span, "directives are not supported"));
        }
        let return_type = match &node.return_type {
            // TS does not allow an annotation on a constructor.
            _ if kind == FunctionKind::Constructor => Type::Void,
            Some(annotation) => self.return_type(&annotation.type_annotation)?,
            None => {
                return Err(self.error(
                    node.span,
                    format!("function `{name}` needs a return type annotation"),
                ));
            }
        };

        // Before this function's own variables are started on.
        let defaults = self.defaults(&node.params)?;
        self.in_class = kind != FunctionKind::Plain;
        self.begin_function();
        self.scopes.push(HashMap::new());

        if let Some(rest) = &node.params.rest {
            return Err(self.error(rest.span, "rest parameters are not supported"));
        }
        let mut params = Vec::new();
        for (param, default) in node.params.items.iter().zip(defaults) {
            params.push(self.param(param, default)?);
        }

        // Parameters and the body's top-level variables share one scope.
        self.predeclare_all(&body.statements)?;
        let mut statements = Vec::new();
        for statement in &body.statements {
            self.statement(statement, &mut statements)?;
        }
        self.scopes.pop();
        self.in_class = false;
        statements.splice(0..0, std::mem::take(&mut self.copies));

        Ok(Function {
            name,
            exported,
            params,
            return_type,
            body: statements,
            pos,
            reassigned: self.reassigned.clone(),
            captured: self.captured.clone(),
            assigned_by_closures: self.assigned_by_closures.clone(),
        })
    }

    pub(crate) fn param(
        &mut self,
        param: &js::FormalParameter,
        default: Option<String>,
    ) -> Lowered<Param> {
        let BindingPattern::BindingIdentifier(id) = &param.pattern else {
            return Err(self.error(param.span, "destructuring is not supported yet"));
        };
        let name = id.name.as_str();
        if param.optional {
            let message = "optional parameters `?` are not supported";
            let help = format!("give it a default value instead: `{name}: T | null = null`");
            return Err(self.error(param.span, message).with_help(help));
        }
        let unsupported = if param.initializer.is_some() && default.is_none() {
            Some("default values are only supported on functions, methods and constructors")
        } else if !param.decorators.is_empty() {
            Some("decorators are not supported")
        } else if param.accessibility.is_some() || param.readonly || param.r#override {
            Some(
                "parameter modifiers are not supported: declare the field in the class and \
                 assign it in the constructor",
            )
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(param.span, message));
        }
        let Some(annotation) = &param.type_annotation else {
            return Err(self.error(
                param.span,
                format!("parameter `{name}` needs a type annotation"),
            ));
        };
        let ty = self.value_type(&annotation.type_annotation)?;
        let id = self.declare(name, false, id.span)?;
        self.mark_initialized(name);
        Ok(Param {
            id,
            name: name.to_string(),
            ty,
            default,
        })
    }
}
