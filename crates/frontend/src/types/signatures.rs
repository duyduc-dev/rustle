//! Function types and the return types of functions.

use crate::ast::Type;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, TSType};

/// `interface F { (a: A): R }`: an interface that is only a call signature, which is
/// the same as the function type `(a: A) => R`.
pub(crate) fn sole_call_signature<'a, 'b>(
    node: &'b js::TSInterfaceDeclaration<'a>,
) -> Option<&'b js::TSCallSignatureDeclaration<'a>> {
    match &node.body.body[..] {
        [js::TSSignature::TSCallSignatureDeclaration(call)] if node.extends.is_empty() => {
            Some(call)
        }
        _ => None,
    }
}

impl Lowerer {
    /// The function type that an interface with only a call signature stands for.
    pub(crate) fn call_signature_type(
        &self,
        call: &js::TSCallSignatureDeclaration,
    ) -> Lowered<Type> {
        if call.type_parameters.is_some() || call.this_param.is_some() {
            return Err(self.error(call.span, "generic and `this` types are not supported"));
        }
        let Some(returns) = &call.return_type else {
            return Err(self.error(call.span, "a call signature needs a return type"));
        };
        self.signature_type(&call.params, &returns.type_annotation)
    }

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
