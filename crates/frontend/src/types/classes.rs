//! Classes.

use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::Field;
use crate::ast::Function;
use crate::ast::Method;
use crate::ast::TypeDecl;
use crate::ast::TypeKind;
use crate::lower::FunctionKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::statements::bound_names;
use crate::types::literal_string;
use oxc_ast::ast::{self as js, ClassElement, TSAccessibility};
use oxc_span::GetSpan;
use std::collections::{HashMap, HashSet};

impl Lowerer {
    pub(crate) fn class(&mut self, node: &js::Class) -> Lowered<TypeDecl> {
        let unsupported = if !node.decorators.is_empty() {
            Some("decorators are not supported")
        } else if node.type_parameters.is_some() {
            Some("generic classes are not supported yet")
        } else if node.heritage.is_some() {
            Some("inheritance with `extends` is not supported")
        } else if !node.implements.is_empty() {
            Some("`implements` is not supported yet")
        } else if node.r#abstract {
            Some("abstract classes are not supported")
        } else if node.declare {
            Some("`declare` is not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(node.span, message));
        }
        let id = node.id.as_ref().expect("checked when registered");
        let class_name = self.own_name(id.name.as_str());

        // The constructor is found first, because field initializers may not use
        // its parameter names.
        let mut constructor_node = None;
        for element in &node.body.body {
            if let ClassElement::MethodDefinition(method) = element
                && method.kind == js::MethodDefinitionKind::Constructor
                // A signature without a body is an overload.
                && constructor_node.replace(method).is_some()
            {
                return Err(self.error(method.span, "a class can have only one constructor"));
            }
        }

        self.current_class = Some(class_name.clone());
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        let mut constructor = None;
        let mut names = HashSet::new();
        for element in &node.body.body {
            match element {
                // Dealt with apart: see `declare_statics`.
                ClassElement::PropertyDefinition(property) if property.r#static => {}
                ClassElement::MethodDefinition(method) if method.r#static => {}
                ClassElement::PropertyDefinition(property) => {
                    let name = self.member_name(&property.key, &mut names)?;
                    let parameters = constructor_node.map(|method| &*method.value.params);
                    fields.push(self.class_field(property, name, parameters)?);
                }
                ClassElement::MethodDefinition(method) => match method.kind {
                    js::MethodDefinitionKind::Constructor => {
                        self.check_member_modifiers(method)?;
                        constructor = Some(self.function(
                            &method.value,
                            "constructor".to_string(),
                            false,
                            FunctionKind::Constructor,
                        )?);
                    }
                    js::MethodDefinitionKind::Method => {
                        self.check_member_modifiers(method)?;
                        let name = self.member_name(&method.key, &mut names)?;
                        let private = method.accessibility == Some(TSAccessibility::Private);
                        let mut function: Function =
                            self.function(&method.value, name, false, FunctionKind::Method)?;
                        function.pos = self.position(method.key.span());
                        methods.push(Method { private, function });
                    }
                    _ => {
                        return Err(
                            self.error(method.span, "getters and setters are not supported yet")
                        );
                    }
                },
                other => {
                    return Err(self.error(
                        other.span(),
                        "only fields, a constructor and methods are supported in classes",
                    ));
                }
            }
        }
        self.current_class = None;
        Ok(TypeDecl {
            name: class_name,
            kind: TypeKind::Class,
            tag: None,
            pos: self.position(id.span),
            fields,
            constructor,
            methods,
        })
    }

    pub(crate) fn check_member_modifiers(&self, method: &js::MethodDefinition) -> Lowered<()> {
        let unsupported = if method.optional {
            Some("optional methods are not supported")
        } else if method.r#override {
            Some("`override` is not supported")
        } else if !method.decorators.is_empty() {
            Some("decorators are not supported")
        } else if method.accessibility == Some(TSAccessibility::Protected) {
            Some("`protected` is not supported: there is no inheritance")
        } else {
            None
        };
        match unsupported {
            Some(message) => Err(self.error(method.span, message)),
            None => Ok(()),
        }
    }

    pub(crate) fn class_field(
        &mut self,
        property: &js::PropertyDefinition,
        name: String,
        constructor_params: Option<&js::FormalParameters>,
    ) -> Lowered<Field> {
        let unsupported = if property.declare {
            Some("`declare` is not supported")
        } else if property.definite {
            Some("`!` declarations are not supported")
        } else if property.r#override {
            Some("`override` is not supported")
        } else if !property.decorators.is_empty() {
            Some("decorators are not supported")
        } else if property.accessibility == Some(TSAccessibility::Protected) {
            Some("`protected` is not supported: there is no inheritance")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(property.span, message));
        }
        let Some(annotation) = &property.type_annotation else {
            return Err(self.error(
                property.span,
                format!("field `{name}` needs a type annotation"),
            ));
        };
        if literal_string(&annotation.type_annotation).is_some() {
            return Err(self.error(
                annotation.type_annotation.span(),
                "only interfaces and object types can have a literal `kind`",
            ));
        }
        let ty = if property.optional {
            self.optional_type(&annotation.type_annotation)?
        } else {
            self.value_type(&annotation.type_annotation)?
        };
        let initializer = match &property.value {
            Some(value) => {
                // TS forbids an initializer to use a constructor parameter's name.
                // Declaring them here, never initialized, rejects such a use.
                self.next_id = 0;
                self.scopes.push(HashMap::new());
                for param in constructor_params.into_iter().flat_map(|p| &p.items) {
                    for id in bound_names(&param.pattern) {
                        self.declare(id.name.as_str(), false, id.span)?;
                    }
                }
                // This is no function's body, so a constant cannot be copied to
                // the start of one: it is read where it is used.
                let outer = std::mem::replace(&mut self.in_initializer, true);
                let value = self.expression(value)?;
                self.in_initializer = outer;
                self.scopes.pop();
                Some(value)
            }
            // As JS does, an optional field starts out as `undefined`.
            None if property.optional => Some(Expr {
                pos: self.position(property.key.span()),
                kind: ExprKind::Undefined,
            }),
            None => None,
        };
        Ok(Field {
            name,
            ty,
            pos: self.position(property.key.span()),
            readonly: property.readonly,
            private: property.accessibility == Some(TSAccessibility::Private),
            initializer,
        })
    }
}
