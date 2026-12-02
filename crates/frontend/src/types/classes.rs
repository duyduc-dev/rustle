//! Classes.

use crate::ast::AssignOp;
use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::Field;
use crate::ast::Function;
use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::ast::Type;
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
    /// The interfaces after `implements`, by their names in the program.
    fn implemented(&self, node: &js::Class) -> Lowered<Vec<String>> {
        let mut names: Vec<String> = Vec::new();
        for implemented in &node.implements {
            let js::TSTypeName::IdentifierReference(id) = &implemented.expression else {
                return Err(self.error(implemented.span, "unsupported type"));
            };
            let written = id.name.as_str();
            let Some(name) = self.type_named(written) else {
                return Err(self.error(id.span, format!("cannot find type `{written}`")));
            };
            if self.generic_types.contains_key(name) || implemented.type_arguments.is_some() {
                let message = "implementing a generic interface is not supported yet";
                return Err(self.error(implemented.span, message));
            }
            if self.types.get(name) != Some(&TypeKind::Interface) {
                let message = format!("`{written}` is a class: `implements` takes an interface");
                return Err(self.error(id.span, message));
            }
            if names.iter().any(|seen| seen == name) {
                let message = format!("`{written}` is implemented twice");
                return Err(self.error(id.span, message));
            }
            names.push(name.to_string());
        }
        Ok(names)
    }

    pub(crate) fn class(&mut self, node: &js::Class) -> Lowered<TypeDecl> {
        let unsupported = if !node.decorators.is_empty() {
            Some("decorators are not supported")
        } else if node.heritage.is_some() {
            Some("inheritance with `extends` is not supported")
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
        // The names with a getter or a setter, which may have one of each.
        let mut accessors = HashSet::new();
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
                        methods.push(self.method(method, name, FunctionKind::Method)?);
                    }
                    js::MethodDefinitionKind::Get | js::MethodDefinitionKind::Set => {
                        self.check_member_modifiers(method)?;
                        let accessor = self.accessor(method, &mut names, &mut accessors)?;
                        methods.push(accessor);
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
        if let (Some(node), Some(lowered)) = (constructor_node, &mut constructor) {
            let params = &node.value.params;
            self.parameter_properties(params, lowered, &mut fields, &mut names)?;
        }
        self.current_class = None;
        let implements = self.implemented(node)?;
        Ok(TypeDecl {
            type_params: Vec::new(),
            parents: Vec::new(),
            implements,
            implementors: Vec::new(),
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
        let ty = match &property.type_annotation {
            Some(annotation) => {
                if literal_string(&annotation.type_annotation).is_some() {
                    return Err(self.error(
                        annotation.type_annotation.span(),
                        "only interfaces and object types can have a literal `kind`",
                    ));
                }
                if property.optional {
                    self.optional_type(&annotation.type_annotation)?
                } else {
                    self.value_type(&annotation.type_annotation)?
                }
            }
            // As in TS, a plain value gives the type: a whole number is a `number`.
            None => match property.value.as_ref().map(|value| self.plain_type(value)) {
                Some(Some(found)) if !property.optional => found?,
                _ => {
                    return Err(self.error(
                        property.span,
                        format!("field `{name}` needs a type annotation"),
                    ));
                }
            },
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

    /// The type of a field's initial value, if it is a plain one: a number, a text,
    /// a boolean, or a new `Map` or `Set` that says what it holds.
    fn plain_type(&self, value: &js::Expression) -> Option<Lowered<Type>> {
        use js::Expression;
        match value {
            Expression::NumericLiteral(_) => Some(Ok(Type::Number)),
            Expression::UnaryExpression(unary)
                if unary.operator == js::UnaryOperator::UnaryNegation
                    && matches!(unary.argument, Expression::NumericLiteral(_)) =>
            {
                Some(Ok(Type::Number))
            }
            Expression::StringLiteral(_) => Some(Ok(Type::String)),
            Expression::TemplateLiteral(template) if template.expressions.is_empty() => {
                Some(Ok(Type::String))
            }
            Expression::BooleanLiteral(_) => Some(Ok(Type::Boolean)),
            Expression::NewExpression(node) => {
                let Expression::Identifier(callee) = &node.callee else {
                    return None;
                };
                let set = self.collection_named(callee.name.as_str())?;
                let arguments = node.type_arguments.as_deref()?;
                Some(self.collection_type(set, node.span, Some(arguments)))
            }
            _ => None,
        }
    }

    /// `constructor(private x: T)` declares the field `x` and starts the constructor
    /// with `this.x = x;`, as TS does.
    fn parameter_properties(
        &mut self,
        params: &js::FormalParameters,
        constructor: &mut Function,
        fields: &mut Vec<Field>,
        names: &mut HashSet<String>,
    ) -> Lowered<()> {
        let mut assignments = Vec::new();
        for (written, param) in params.items.iter().zip(&constructor.params) {
            if written.accessibility.is_none() && !written.readonly {
                continue;
            }
            if !names.insert(param.name.clone()) {
                return Err(self.error(written.span, format!("`{}` is declared twice", param.name)));
            }
            let pos = self.position(written.span);
            fields.push(Field {
                name: param.name.clone(),
                ty: param.ty.clone(),
                pos,
                readonly: written.readonly,
                private: written.accessibility == Some(TSAccessibility::Private),
                initializer: None,
            });
            let expr = |kind| Expr { pos, kind };
            assignments.push(Stmt {
                pos,
                kind: StmtKind::AssignField {
                    object: expr(ExprKind::This),
                    field: param.name.clone(),
                    op: AssignOp::Set,
                    value: expr(ExprKind::Variable {
                        id: param.id,
                        name: param.name.clone(),
                    }),
                },
            });
        }
        constructor.body.splice(0..0, assignments);
        Ok(())
    }
}
