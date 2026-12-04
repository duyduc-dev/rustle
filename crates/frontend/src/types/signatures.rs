//! Function types and the return types of functions.

use crate::ast::{RecordKey, Type};
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, TSType};
use oxc_span::GetSpan;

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

/// `interface D { [key: string]: V }`: an interface that is only an index signature,
/// which is the same as `Record<string, V>`.
pub(crate) fn sole_index_signature<'a, 'b>(
    node: &'b js::TSInterfaceDeclaration<'a>,
) -> Option<&'b js::TSIndexSignature<'a>> {
    match &node.body.body[..] {
        [js::TSSignature::TSIndexSignature(index)] if node.extends.is_empty() => Some(index),
        _ => None,
    }
}

/// Is this interface only another way to write a function type or a `Record`?
pub(crate) fn is_signature_alias(node: &js::TSInterfaceDeclaration) -> bool {
    sole_call_signature(node).is_some() || sole_index_signature(node).is_some()
}

impl Lowerer {
    /// The `Record` that an interface with only an index signature stands for.
    pub(crate) fn index_signature_type(&self, index: &js::TSIndexSignature) -> Lowered<Type> {
        let key = match &index.parameter.type_annotation.type_annotation {
            TSType::TSStringKeyword(_) => RecordKey::String,
            TSType::TSNumberKeyword(_) => RecordKey::Number,
            other => {
                let message = "an index signature takes a `string` or a `number` key";
                return Err(self.error(other.span(), message));
            }
        };
        let value = self.held_type(&index.type_annotation.type_annotation)?;
        Ok(Type::Record(Box::new(value), key))
    }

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
            TSType::TSNeverKeyword(span) => Err(self
                .error(
                    span.span,
                    "`never` is only supported as the return type of a function or a method",
                )
                .with_help(
                    "a function type, an arrow function or an interface cannot return `never` yet",
                )),
            // `x is T` is a `boolean` that also says what `x` is.
            TSType::TSTypePredicate(predicate) => {
                if predicate.asserts {
                    return Err(self.error(
                        predicate.span,
                        "`asserts x is T` functions are not supported",
                    ));
                }
                if let Some(annotation) = &predicate.type_annotation {
                    self.value_type(&annotation.type_annotation)?;
                }
                Ok(Type::Boolean)
            }
            // `this`: the class the method is written in. (A subclass that inherits the
            // method gets the class's own type back, not its own.)
            TSType::TSThisType(node) => {
                let Some(class) = &self.current_class else {
                    let message = "`this` as a type can only be the return type of a method";
                    return Err(self.error(node.span, message));
                };
                if self.type_params.is_empty() {
                    return Ok(Type::Object(class.clone()));
                }
                let params = self.type_params.iter().cloned().map(Type::Param).collect();
                Ok(Type::Applied(class.clone(), params))
            }
            other => self.value_type(other),
        }
    }

    /// The return type of a function or a method, which may be `never`.
    pub(crate) fn declared_return_type(&self, ty: &TSType) -> Lowered<Type> {
        match ty {
            TSType::TSNeverKeyword(_) => Ok(Type::Never),
            other => self.return_type(other),
        }
    }
}
