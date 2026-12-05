//! Functions, methods and their parameters.

use crate::ast::Access;
use crate::ast::BindingId;
use crate::ast::Function;
use crate::ast::Param;
use crate::ast::Stmt;
use crate::ast::Type;
use crate::lower::Body;
use crate::lower::Head;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::lower::defaults::literal_default_type;
use crate::lower::returns_value;
use oxc_ast::ast::{self as js, BindingPattern};
use oxc_span::GetSpan;
use std::collections::HashSet;

/// What kind of function is being lowered.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FunctionKind {
    Plain,
    Method,
    /// `set name(value)`, which writes no return type.
    Setter,
    Constructor,
}

/// The names in `<T, U>`, and what each `extends`.
type Parameters = (Vec<String>, Vec<(String, Type)>);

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
        } else if node.this_param.is_some() {
            Some("`this` parameters are not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(node.span, message));
        }

        // A method sees the type parameters of its class.
        let outer = self.type_params.clone();
        let (own, bounds) = self.type_parameters(node, &name, exported, kind)?;
        let method_params = if kind == FunctionKind::Method {
            self.type_params.extend(own.iter().cloned());
            own.clone()
        } else {
            Vec::new()
        };
        if kind == FunctionKind::Plain {
            self.type_params = own;
        }
        let pos = self.position(node.id.as_ref().map_or(node.span, |id| id.span));
        let body = match &node.body {
            Some(body) => Body::Block(body),
            None if self.lowering_abstract => Body::Absent,
            None => {
                return Err(self.error(node.span, format!("function `{name}` needs a body")));
            }
        };
        let return_type = match &node.return_type {
            // TS does not allow an annotation on a setter or a constructor.
            None if kind == FunctionKind::Setter => Type::Void,
            _ if kind == FunctionKind::Constructor => Type::Void,
            Some(annotation) => self.declared_return_type(&annotation.type_annotation)?,
            // As in TS: a body with no `return value` gives `void`.
            None if node.body.as_ref().is_some_and(|body| !returns_value(body)) => Type::Void,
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
        let mut function = self.finish_function(head, &node.params, body)?;
        function.bounds = bounds;
        if kind == FunctionKind::Method {
            // Only a method's own: those of its class are the class's to settle.
            function.type_params = method_params;
        }
        self.type_params = outer;
        self.in_class = false;
        Ok(function)
    }

    /// `<T, U>` after a function's name. Only a plain function may have them, and
    /// nothing is said about what they stand for.
    fn type_parameters(
        &self,
        node: &js::Function,
        _name: &str,
        exported: bool,
        kind: FunctionKind,
    ) -> Lowered<Parameters> {
        let Some(declaration) = &node.type_parameters else {
            return Ok((Vec::new(), Vec::new()));
        };
        if matches!(kind, FunctionKind::Setter | FunctionKind::Constructor) {
            let message = "a constructor or a setter cannot have type parameters";
            return Err(self.error(declaration.span, message));
        }
        if exported {
            let message = "a generic function cannot be exported to JavaScript";
            return Err(self.error(declaration.span, message));
        }
        let (names, bounds) = self.parameter_bounds(declaration, true, false)?;
        let has_default = node
            .params
            .items
            .iter()
            .any(|param| param.initializer.is_some() || param.optional);
        if has_default {
            let message = "a generic function cannot have default values yet";
            return Err(self.error(node.params.span, message));
        }
        Ok((names, bounds))
    }

    /// The names in `<T, U>` after a class or interface. Nothing is said about what
    /// they stand for, so a constraint is an error.
    pub(crate) fn parameter_names(
        &self,
        declaration: &js::TSTypeParameterDeclaration,
    ) -> Lowered<Vec<String>> {
        let (names, bounds) = self.parameter_bounds(declaration, false, true)?;
        debug_assert!(bounds.is_empty());
        Ok(names)
    }

    /// The names in `<T, U>`, and the type each `extends`, if the caller allows it.
    pub(crate) fn parameter_bounds(
        &self,
        declaration: &js::TSTypeParameterDeclaration,
        allow_bounds: bool,
        allow_defaults: bool,
    ) -> Lowered<Parameters> {
        let mut names: Vec<String> = Vec::new();
        let mut bounds: Vec<(String, Type)> = Vec::new();
        for parameter in &declaration.params {
            let written = parameter.name.name.as_str();
            if let Some(constraint) = &parameter.constraint {
                if !allow_bounds {
                    let message = "a constraint on a type parameter of a class or interface is \
                                   not supported yet";
                    return Err(self.error(constraint.span(), message));
                }
                let bound = self.held_type(constraint)?;
                if bound.has_param() {
                    let message = "a constraint that names a type parameter is not supported yet";
                    return Err(self.error(constraint.span(), message));
                }
                bounds.push((written.to_string(), bound));
            }
            if let Some(default) = &parameter.default
                && !allow_defaults
            {
                let message = "a default for a type parameter is only supported on a class, an interface or a type";
                return Err(self.error(default.span(), message));
            }
            if names.iter().any(|seen| seen == written) {
                let message = format!("type parameter `{written}` is declared twice");
                return Err(self.error(parameter.span, message));
            }
            if self.has_type(written) {
                let message = format!(
                    "type parameter `{written}` has the name of a type that is already declared"
                );
                return Err(self.error(parameter.span, message));
            }
            names.push(written.to_string());
        }
        Ok((names, bounds))
    }

    /// One parameter. A destructured one adds to `first` what the function
    /// does before anything else. Only an arrow function, which has `untyped`,
    /// may leave out its type.
    pub(crate) fn param(
        &mut self,
        param: &js::FormalParameter,
        default: Option<String>,
        first: &mut Vec<Stmt>,
        untyped: Option<&mut HashSet<BindingId>>,
    ) -> Lowered<Param> {
        let plain = match &param.pattern {
            BindingPattern::BindingIdentifier(id) => Some(id),
            _ => None,
        };
        let unsupported = if param.optional && default.is_none() {
            Some("`?` parameters are only supported on functions, methods and constructors")
        } else if param.initializer.is_some() && default.is_none() {
            Some("default values are only supported on functions, methods and constructors")
        } else if !param.decorators.is_empty() {
            Some("decorators are not supported")
        } else if param.r#override && self.base_of_current.is_none() {
            Some("`override` is not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(param.span, message));
        }
        let ty = match &param.type_annotation {
            Some(annotation) if param.optional => {
                self.optional_type(&annotation.type_annotation)?
            }
            // `assertNever(x: never)`: the argument is whatever `tsc` has narrowed
            // to nothing, so the function can never really be called.
            Some(annotation)
                if matches!(
                    annotation.type_annotation,
                    oxc_ast::ast::TSType::TSNeverKeyword(_)
                ) =>
            {
                Type::Never
            }
            Some(annotation) => self.value_type(&annotation.type_annotation)?,
            None if let Some(ty) = literal_default_type(param) => ty,
            // The checker gives it one.
            None if untyped.is_some() => Type::Void,
            None => {
                let message = match plain {
                    Some(id) => format!("parameter `{}` needs a type annotation", id.name),
                    None => {
                        "a destructured parameter needs a type annotation, as in `{ a }: T`".into()
                    }
                };
                return Err(self.error(param.span, message));
            }
        };
        let (id, name) = match plain {
            Some(id) => {
                let name = id.name.as_str();
                let binding = self.declare(name, false, id.span)?;
                self.mark_initialized(name);
                (binding, name.to_string())
            }
            None => self.destructured_param(param, first)?,
        };
        if let Some(untyped) = untyped.filter(|_| param.type_annotation.is_none()) {
            untyped.insert(id);
        }
        Ok(Param {
            id,
            name,
            ty,
            default,
            rest: false,
        })
    }

    /// `...name: T[]`, the last parameter of a function, method or constructor.
    pub(crate) fn rest_param(
        &mut self,
        rest: &js::FormalParameterRest,
        exported: bool,
    ) -> Lowered<Param> {
        let BindingPattern::BindingIdentifier(id) = &rest.rest.argument else {
            return Err(self.error(rest.span, "a rest parameter must be a plain name"));
        };
        let unsupported = if exported {
            Some("an exported function cannot have a rest parameter yet")
        } else if !rest.decorators.is_empty() {
            Some("decorators are not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(rest.span, message));
        }
        let Some(annotation) = &rest.type_annotation else {
            let message = format!("parameter `{}` needs a type annotation", id.name);
            return Err(self.error(rest.span, message));
        };
        let ty = self.value_type(&annotation.type_annotation)?;
        if !matches!(ty, Type::Array(_, Access::Full)) {
            let message = format!(
                "rest parameter `{}` must be an array, as in `...{}: i32[]`",
                id.name, id.name
            );
            return Err(self.error(rest.span, message));
        }
        let binding = self.declare(id.name.as_str(), false, id.span)?;
        self.mark_initialized(id.name.as_str());
        Ok(Param {
            id: binding,
            name: id.name.to_string(),
            ty,
            default: None,
            rest: true,
        })
    }
}

impl Lowerer {
    /// The default of each type parameter in `<A, B = number>`, if it has one. A
    /// default is a built-in type, and one that has a default is not followed by
    /// one that has none.
    pub(crate) fn parameter_defaults(
        &self,
        declaration: &js::TSTypeParameterDeclaration,
    ) -> Lowered<Vec<Option<Type>>> {
        let mut defaults = Vec::new();
        for parameter in &declaration.params {
            let found = match &parameter.default {
                Some(default) => Some(self.held_type(default)?),
                None => None,
            };
            if found.is_none() && defaults.iter().any(Option::is_some) {
                let message = "a required type parameter cannot follow one with a default";
                return Err(self.error(parameter.span, message));
            }
            defaults.push(found);
        }
        Ok(defaults)
    }
}
