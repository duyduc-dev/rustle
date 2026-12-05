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
        // Other elements are all one type here: `tsc` knows which has what.
        ("HTMLButtonElement", Type::Element),
        ("HTMLFormElement", Type::Element),
        ("HTMLDivElement", Type::Element),
        ("HTMLSpanElement", Type::Element),
        ("HTMLParagraphElement", Type::Element),
        ("HTMLAnchorElement", Type::Element),
        ("HTMLUListElement", Type::Element),
        ("HTMLLIElement", Type::Element),
        ("HTMLInputElement", Type::Input),
        ("KeyboardEvent", Type::KeyboardEvent),
        ("SubmitEvent", Type::SubmitEvent),
        ("DOMRect", Type::Rect),
    ]
    .into_iter()
    .find_map(|(name, ty)| is_named(reference, name).then_some(ty))
}

/// Is this the type name `i32`?
pub(crate) fn is_i32(reference: &js::TSTypeReference) -> bool {
    reference.type_arguments.is_none() && is_named(reference, "i32")
}

/// The errors that JavaScript has built in, which can be thrown.
pub(crate) const ERRORS: [&str; 6] = [
    "Error",
    "RangeError",
    "TypeError",
    "SyntaxError",
    "EvalError",
    "URIError",
];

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
                if operator.operator == js::TSTypeOperatorOperator::Keyof =>
            {
                self.keyof_type(&operator.type_annotation, operator.span)
            }
            TSType::TSTypeOperatorType(operator)
                if operator.operator == js::TSTypeOperatorOperator::Readonly =>
            {
                match self.value_type(&operator.type_annotation)? {
                    Type::Array(element, _) => Ok(Type::Array(element, Access::ReadOnly)),
                    // `tsc` refuses a write to it; tsrs has one kind of tuple.
                    tuple @ Type::Tuple(_) => Ok(tuple),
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
            // What `exec` and `match` give is a list of texts, as in TS.
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_none()
                    && ["RegExpExecArray", "RegExpMatchArray"]
                        .iter()
                        .any(|name| is_named(reference, name) && !self.has_type(name)) =>
            {
                Ok(Type::Array(Box::new(Type::String), Access::Full))
            }
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_none()
                    && is_named(reference, "RegExp")
                    && !self.has_type("RegExp") =>
            {
                Ok(Type::RegExp)
            }
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_none()
                    && is_named(reference, "Date")
                    && !self.has_type("Date") =>
            {
                Ok(Type::Date)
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
            // `Partial<User>` and the like: named when the file was walked.
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_some()
                    && !self.declares(&reference.type_name)
                    && self.file().inline.contains_key(&reference.span.start) =>
            {
                Ok(Type::Object(
                    self.file().inline[&reference.span.start].clone(),
                ))
            }
            TSType::TSTypeReference(reference)
                if reference.type_arguments.is_some() && self.declares(&reference.type_name) =>
            {
                self.applied_type(reference)
            }
            TSType::TSTypeReference(reference) if reference.type_arguments.is_none() => {
                let js::TSTypeName::IdentifierReference(id) = &reference.type_name else {
                    return Err(self.error(reference.span, "unsupported type"));
                };
                let written = id.name.as_str();
                if self.type_params.iter().any(|param| param == written) {
                    return Ok(Type::Param(written.to_string()));
                }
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
                if !self.types.contains_key(name) && !self.generic_aliases.contains_key(name) {
                    return Err(missing());
                }
                if let Some(wanted) = self.generic_types.get(name) {
                    // Every type parameter has a default: `Box` is `Box<number>`.
                    if let Some(args) = self.all_defaults(name) {
                        return self.applied(name, args);
                    }
                    let message = format!("`{written}` expects {}, found 0", count(*wanted));
                    return Err(self.error(id.span, message));
                }
                Ok(Type::Object(name.to_string()))
            }
            TSType::TSIntersectionType(node) => {
                match self
                    .file()
                    .inline
                    .get(&super::derived::intersection_key(node))
                {
                    Some(name) => Ok(Type::Object(name.clone())),
                    None => Err(self.error(node.span, "unsupported type")),
                }
            }
            TSType::TSTupleType(tuple) => self.tuple_type(tuple),
            TSType::TSParenthesizedType(inner) => self.value_type(&inner.type_annotation),
            TSType::TSUnionType(union) => self.union_type(union),
            TSType::TSFunctionType(function) => self.function_type(function),
            TSType::TSLiteralType(literal) => match literal_string(ty) {
                Some(text) => Ok(Type::Text(vec![text])),
                // `1`, `-1`: a number. The file is valid TS, so `tsc` checks which.
                None if is_number_literal(&literal.literal) => Ok(Type::Number),
                None => Err(self
                    .error(
                        literal.span,
                        "only a string or a number can be a literal type",
                    )
                    .with_help("use `number`, `i32` or `boolean`")),
            },
            TSType::TSTypeLiteral(literal) => match self.file().inline.get(&literal.span.start) {
                Some(name) => match self.inline_generic.get(name) {
                    Some(params) => Ok(Type::Applied(
                        name.clone(),
                        params.iter().cloned().map(Type::Param).collect(),
                    )),
                    None => Ok(Type::Object(name.clone())),
                },
                None => Err(self
                    .error(literal.span, "unsupported type")
                    .with_help("declare an interface for an object type")),
            },
            other => Err(self.error(other.span(), "unsupported type").with_help(
                "the types supported so far are `number`, `i32`, `boolean`, `string`, \
                 interfaces, classes and arrays of these",
            )),
        }
    }

    /// Does the file declare a type with this name?
    fn declares(&self, name: &js::TSTypeName) -> bool {
        matches!(name, js::TSTypeName::IdentifierReference(id)
            if self.type_named(id.name.as_str()).is_some())
    }

    /// `Box<number>`: a generic class or interface with its types.
    fn applied_type(&self, reference: &js::TSTypeReference) -> Lowered<Type> {
        let js::TSTypeName::IdentifierReference(id) = &reference.type_name else {
            return Err(self.error(reference.span, "unsupported type"));
        };
        let written = id.name.as_str();
        let missing = || self.error(id.span, format!("cannot find type `{written}`"));
        let name = self.type_named(written).ok_or_else(missing)?;
        let arguments = reference
            .type_arguments
            .as_ref()
            .expect("the caller checked");
        if self.pending_aliases.contains(name) {
            self.waiting.set(true);
            return Err(self.error(id.span, format!("type `{written}` is not ready")));
        }
        let Some(&wanted) = self.generic_types.get(name) else {
            if self.types.contains_key(name) || self.aliases.contains_key(name) {
                let message = format!("`{written}` has no type parameters");
                return Err(self.error(reference.span, message));
            }
            return Err(missing());
        };
        let given = arguments.params.len();
        let defaults = self.generic_defaults.get(name);
        let required = defaults.map_or(wanted, |d| d.iter().take_while(|d| d.is_none()).count());
        if given > wanted || given < required {
            let expects = if required == wanted {
                count(wanted)
            } else {
                format!("{required} to {wanted} type arguments")
            };
            let message = format!("`{written}` expects {expects}, found {given}");
            return Err(self.error(arguments.span, message));
        }
        let mut args = arguments
            .params
            .iter()
            .map(|argument| self.held_type(argument))
            .collect::<Lowered<Vec<Type>>>()?;
        // The rest are what the declaration says.
        if let Some(defaults) = defaults {
            args.extend(defaults[given..].iter().flatten().cloned());
        }
        self.applied(name, args)
    }

    /// The defaults of a generic declaration, if every type parameter has one.
    fn all_defaults(&self, name: &str) -> Option<Vec<Type>> {
        let defaults = self.generic_defaults.get(name)?;
        defaults.iter().cloned().collect()
    }

    /// `name` with its types: a generic `type` is only a name, so its types go
    /// in its place.
    fn applied(&self, name: &str, args: Vec<Type>) -> Lowered<Type> {
        if let Some((names, body)) = self.generic_aliases.get(name) {
            let types = names.iter().cloned().zip(args).collect();
            return Ok(crate::ast::substituted(body, &types));
        }
        Ok(Type::Applied(name.to_string(), args))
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
            // `x?: T | null` may be `null`, `undefined`, or a `T`.
            Type::Nullable(inner, _) => Ok(Type::Nullable(inner, Nothing::Both)),
            other => Ok(Type::Nullable(Box::new(other), Nothing::Undefined)),
        }
    }
}

/// "1 type argument", "2 type arguments".
pub(crate) fn count(number: usize) -> String {
    let plural = if number == 1 { "" } else { "s" };
    format!("{number} type argument{plural}")
}

/// `1`, `2.5` or `-1` written as a type.
fn is_number_literal(literal: &js::TSLiteral) -> bool {
    match literal {
        js::TSLiteral::NumericLiteral(_) => true,
        js::TSLiteral::UnaryExpression(unary) => {
            unary.operator == oxc_syntax::operator::UnaryOperator::UnaryNegation
                && matches!(unary.argument, js::Expression::NumericLiteral(_))
        }
        _ => false,
    }
}
