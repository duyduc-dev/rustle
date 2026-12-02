//! Type annotations.

use crate::ast::Access;
use crate::ast::Nothing;
use crate::ast::Type;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::types::literal_string;
use oxc_ast::ast::{self as js, TSType};
use oxc_span::GetSpan;

/// The browser type this names, if it does.
pub(crate) fn page_type(reference: &js::TSTypeReference) -> Option<Type> {
    [
        ("HTMLElement", Type::Element),
        ("HTMLInputElement", Type::Input),
        ("KeyboardEvent", Type::KeyboardEvent),
        ("SubmitEvent", Type::SubmitEvent),
    ]
    .into_iter()
    .find_map(|(name, ty)| is_named(reference, name).then_some(ty))
}

/// Is this the type name `i32`?
pub(crate) fn is_i32(reference: &js::TSTypeReference) -> bool {
    reference.type_arguments.is_none() && is_named(reference, "i32")
}

/// The errors that JavaScript has built in, which can be thrown.
pub(crate) const ERRORS: [&str; 3] = ["Error", "RangeError", "TypeError"];

pub(crate) fn is_named(reference: &js::TSTypeReference, name: &str) -> bool {
    matches!(
        &reference.type_name,
        js::TSTypeName::IdentifierReference(id) if id.name == name
    )
}

impl Lowerer {
    /// The type of a variable or parameter.
    pub(crate) fn value_type(&self, ty: &TSType) -> Lowered<Type> {
        match ty {
            TSType::TSNumberKeyword(_) => Ok(Type::Number),
            TSType::TSBooleanKeyword(_) => Ok(Type::Boolean),
            TSType::TSStringKeyword(_) => Ok(Type::String),
            TSType::TSTypeReference(reference) if is_i32(reference) => Ok(Type::I32),
            TSType::TSArrayType(array) => {
                let element = self.held_type(&array.element_type)?;
                Ok(Type::Array(Box::new(element), Access::Full))
            }
            TSType::TSTypeOperatorType(operator)
                if operator.operator == js::TSTypeOperatorOperator::Readonly =>
            {
                match self.value_type(&operator.type_annotation)? {
                    Type::Array(element, _) => Ok(Type::Array(element, Access::ReadOnly)),
                    _ => Err(self.error(
                        operator.span,
                        "`readonly` can only be written before an array type",
                    )),
                }
            }
            TSType::TSTypeReference(reference)
                if is_named(reference, "ReadonlyArray")
                    && !self.has_type("ReadonlyArray")
                    && reference
                        .type_arguments
                        .as_ref()
                        .is_some_and(|arguments| arguments.params.len() == 1) =>
            {
                let arguments = reference.type_arguments.as_ref().expect("just checked");
                let element = self.held_type(&arguments.params[0])?;
                Ok(Type::Array(Box::new(element), Access::ReadOnly))
            }
            // `Array<T>` is the same as `T[]`.
            TSType::TSTypeReference(reference)
                if is_named(reference, "Array")
                    && reference
                        .type_arguments
                        .as_ref()
                        .is_some_and(|arguments| arguments.params.len() == 1) =>
            {
                let arguments = reference.type_arguments.as_ref().expect("just checked");
                let element = self.held_type(&arguments.params[0])?;
                Ok(Type::Array(Box::new(element), Access::Full))
            }
            TSType::TSTypeReference(reference)
                if (is_named(reference, "Map") && !self.has_type("Map"))
                    || (is_named(reference, "Set") && !self.has_type("Set")) =>
            {
                let set = is_named(reference, "Set");
                let arguments = reference.type_arguments.as_deref();
                self.collection_type(set, reference.span, arguments)
            }
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_none()
                    && ERRORS
                        .iter()
                        .any(|error| is_named(reference, error) && !self.has_type(error)) =>
            {
                Ok(Type::Error)
            }
            TSType::TSTypeReference(reference)
                if is_named(reference, "WeakRef") && !self.has_type("WeakRef") =>
            {
                self.weak_type(reference.span, reference.type_arguments.as_deref())
            }
            TSType::TSTypeReference(reference)
                if is_named(reference, "Record") && !self.has_type("Record") =>
            {
                self.record_type(reference.span, reference.type_arguments.as_deref())
            }
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_none() && page_type(reference).is_some() =>
            {
                self.uses_dom.set(true);
                Ok(page_type(reference).expect("just checked"))
            }
            TSType::TSTypeReference(reference) if reference.type_arguments.is_none() => {
                let js::TSTypeName::IdentifierReference(id) = &reference.type_name else {
                    return Err(self.error(reference.span, "unsupported type"));
                };
                let written = id.name.as_str();
                let missing = || self.error(id.span, format!("cannot find type `{written}`"));
                let Some(name) = self.type_named(written) else {
                    return Err(missing());
                };
                if let Some(named) = self.aliases.get(name) {
                    return Ok(named.clone());
                }
                if self.pending_aliases.contains(name) {
                    self.waiting.set(true);
                    return Err(self.error(id.span, format!("type `{written}` is not ready")));
                }
                if !self.types.contains_key(name) {
                    return Err(missing());
                }
                Ok(Type::Object(name.to_string()))
            }
            TSType::TSParenthesizedType(inner) => self.value_type(&inner.type_annotation),
            TSType::TSUnionType(union) => self.union_type(union),
            TSType::TSFunctionType(function) => self.function_type(function),
            TSType::TSLiteralType(literal) => match literal_string(ty) {
                Some(text) => Ok(Type::Text(vec![text])),
                None => Err(self
                    .error(literal.span, "only a string can be a literal type")
                    .with_help("use `number`, `i32` or `boolean`")),
            },
            TSType::TSTypeLiteral(literal) => Err(self
                .error(literal.span, "unsupported type")
                .with_help("declare an interface for an object type")),
            other => Err(self.error(other.span(), "unsupported type").with_help(
                "the types supported so far are `number`, `i32`, `boolean`, `string`, \
                 interfaces, classes and arrays of these",
            )),
        }
    }

    /// The type of what an array, a map or a set holds.
    pub(crate) fn held_type(&self, ty: &TSType) -> Lowered<Type> {
        let held = self.value_type(ty)?;
        if held.is_undefinable() {
            return Err(self
                .error(ty.span(), "`undefined` cannot be held in a collection yet")
                .with_help("use `T | null` here"));
        }
        Ok(held)
    }

    /// `T | undefined`, for a `?` after a name of type `ty`.
    pub(crate) fn optional_type(&self, ty: &TSType) -> Lowered<Type> {
        match self.value_type(ty)? {
            Type::Nullable(inner, Nothing::Undefined) => {
                Ok(Type::Nullable(inner, Nothing::Undefined))
            }
            Type::Nullable(..) => {
                Err(self.error(ty.span(), "`?` together with `| null` is not supported yet"))
            }
            other => Ok(Type::Nullable(Box::new(other), Nothing::Undefined)),
        }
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
