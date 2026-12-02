//! Function types and the return types of functions.

use crate::ast::Type;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, TSType};

impl Lowerer {
    /// `(a: A) => R`
    pub(crate) fn function_type(&self, function: &js::TSFunctionType) -> Lowered<Type> {
        if function.type_parameters.is_some() || function.this_param.is_some() {
            return Err(self.error(function.span, "generic and `this` types are not supported"));
        }
        self.signature_type(&function.params, &function.return_type.type_annotation)
    }

    /// The type of a function with these parameters and this return type.
    pub(crate) fn signature_type(
        &self,
        written: &js::FormalParameters,
        returns: &TSType,
    ) -> Lowered<Type> {
        if let Some(rest) = &written.rest {
            return Err(self.error(rest.span, "rest parameters are not supported"));
        }
        let mut params = Vec::new();
        for param in &written.items {
            let Some(annotation) = &param.type_annotation else {
                return Err(self.error(
                    param.span,
                    "every parameter in a function type needs a type annotation",
                ));
            };
            if param.optional {
                return Err(self.error(param.span, "optional parameters are not supported yet"));
            }
            params.push(self.value_type(&annotation.type_annotation)?);
        }
        let returns = self.return_type(returns)?;
        Ok(Type::Function {
            params,
            returns: Box::new(returns),
        })
    }

    pub(crate) fn return_type(&self, ty: &TSType) -> Lowered<Type> {
        match ty {
            TSType::TSVoidKeyword(_) => Ok(Type::Void),
            other => self.value_type(other),
        }
    }
}
