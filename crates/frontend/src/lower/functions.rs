//! Functions, methods and their parameters.

use crate::ast::Function;
use crate::ast::Param;
use crate::ast::Type;
use crate::lower::Body;
use crate::lower::Head;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, BindingPattern};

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

        let head = Head {
            name,
            exported,
            pos,
            return_type,
        };
        self.in_class = kind != FunctionKind::Plain;
        let function = self.finish_function(head, &node.params, Body::Block(body));
        self.in_class = false;
        function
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
        let unsupported = if param.optional && default.is_none() {
            Some("`?` parameters are only supported on functions, methods and constructors")
        } else if param.initializer.is_some() && default.is_none() {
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
        let ty = if param.optional {
            self.optional_type(&annotation.type_annotation)?
        } else {
            self.value_type(&annotation.type_annotation)?
        };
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
