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
use crate::lower::AbstractDeclared;
use crate::lower::AbstractField;
use crate::lower::AbstractMember;
use crate::lower::FunctionKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::statements::bound_names;
use crate::types::count;
use crate::types::literal_string;
use oxc_ast::ast::{self as js, ClassElement, TSAccessibility};
use oxc_span::GetSpan;
use std::collections::{HashMap, HashSet};

/// `protected` is `private` here: a class that extends gets a copy of the member,
/// and nothing else may use it.
fn hidden(accessibility: Option<TSAccessibility>) -> bool {
    matches!(
        accessibility,
        Some(TSAccessibility::Private | TSAccessibility::Protected)
    )
}

impl Lowerer {
    /// The interfaces after `implements`, by their names in the program.
    fn implemented(&self, node: &js::Class) -> Lowered<(Vec<String>, Vec<Type>)> {
        let mut names: Vec<String> = Vec::new();
        let mut applied: Vec<Type> = Vec::new();
        for implemented in &node.implements {
            let js::TSTypeName::IdentifierReference(id) = &implemented.expression else {
                return Err(self.error(implemented.span, "unsupported type"));
            };
            let written = id.name.as_str();
            let Some(name) = self.type_named(written) else {
                return Err(self.error(id.span, format!("cannot find type `{written}`")));
            };
            if self.types.get(name) != Some(&TypeKind::Interface) {
                let message = format!("`{written}` is a class: `implements` takes an interface");
                return Err(self.error(id.span, message));
            }
            if names.iter().any(|seen| seen == name) {
                let message = format!("`{written}` is implemented twice");
                return Err(self.error(id.span, message));
            }
            names.push(name.to_string());
            if let Some(&wanted) = self.generic_types.get(name) {
                let given = implemented
                    .type_arguments
                    .as_ref()
                    .map_or(0, |a| a.params.len());
                if given != wanted {
                    let message = format!("`{written}` expects {}, found {given}", count(wanted));
                    return Err(self.error(implemented.span, message));
                }
                let mut args = Vec::new();
                for argument in &implemented.type_arguments.as_ref().expect("counted").params {
                    args.push(self.held_type(argument)?);
                }
                applied.push(Type::Applied(name.to_string(), args));
                // Not an interface of its own until it has its types.
                names.pop();
            } else if implemented.type_arguments.is_some() {
                let message = format!("`{written}` has no type parameters");
                return Err(self.error(implemented.span, message));
            }
        }
        Ok((names, applied))
    }

    pub(crate) fn class(&mut self, node: &js::Class) -> Lowered<TypeDecl> {
        let unsupported = if !node.decorators.is_empty() {
            Some("decorators are not supported")
        } else if node.declare {
            Some("`declare` is not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(node.span, message));
        }
        let id = node.id.as_ref().expect("checked when registered");
        let written = self.own_name(id.name.as_str());
        let parent = self.superclass.get(&written).cloned();
        // A class that others extend is an interface; the class is behind it.
        let class_name = if self.bases.contains(&written) {
            let name = format!("__{written}");
            let file = self.files[self.current].name.clone();
            self.renamed
                .add_member(name.clone(), id.name.to_string(), file);
            name
        } else {
            written.clone()
        };
        if let Some(parent) = &parent
            && !self.lowered_classes.contains_key(parent)
        {
            let base = self.renamed.written(parent);
            let message = format!("class `{base}` is used before its declaration");
            return Err(self.error(node.span, message));
        }
        self.base_of_current = parent.clone();
        self.super_calls.clear();
        // A class that extends `Error` has its `message` and `name`, and a `super(message)`.
        let error_base = self.error_classes.get(&written).cloned();
        let extends = parent.is_some() || error_base.is_some();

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

        self.current_class = Some(written.clone());
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        let mut constructor = None;
        let mut names = HashSet::new();
        // The names with a getter or a setter, which may have one of each.
        let mut accessors = HashSet::new();
        let mut own_abstract = AbstractDeclared::default();
        for element in &node.body.body {
            match element {
                ClassElement::PropertyDefinition(property)
                    if property.r#type
                        == js::PropertyDefinitionType::TSAbstractPropertyDefinition =>
                {
                    if !node.r#abstract {
                        let message =
                            "abstract properties can only appear within an abstract class";
                        return Err(self.error(property.span, message));
                    }
                    let name = self.member_name(&property.key, &mut names)?;
                    let field = self.class_field(property, name, None, extends)?;
                    own_abstract.fields.push(AbstractField {
                        origin: written.clone(),
                        field,
                    });
                }
                ClassElement::MethodDefinition(method)
                    if method.r#type == js::MethodDefinitionType::TSAbstractMethodDefinition =>
                {
                    let message = if !node.r#abstract {
                        Some("abstract methods can only appear within an abstract class")
                    } else if method.kind != js::MethodDefinitionKind::Method {
                        Some("abstract getters and setters are not supported yet")
                    } else {
                        None
                    };
                    if let Some(message) = message {
                        return Err(self.error(method.span, message));
                    }
                    self.check_member_modifiers(method, extends)?;
                    let name = self.member_name(&method.key, &mut names)?;
                    own_abstract.methods.push(AbstractMember {
                        origin: written.clone(),
                        method: self.abstract_method(method, name)?,
                    });
                }
                // Dealt with apart: see `declare_statics`.
                ClassElement::PropertyDefinition(property) if property.r#static => {}
                ClassElement::MethodDefinition(method) if method.r#static => {}
                ClassElement::StaticBlock(_) => {}
                ClassElement::PropertyDefinition(property) => {
                    let name = self.member_name(&property.key, &mut names)?;
                    let parameters = constructor_node.map(|method| &*method.value.params);
                    fields.push(self.class_field(property, name, parameters, extends)?);
                }
                ClassElement::MethodDefinition(method) => match method.kind {
                    js::MethodDefinitionKind::Constructor => {
                        self.check_member_modifiers(method, extends)?;
                        // The variables of the base's constructor, which is part of
                        // this one, come first.
                        self.first_id = parent
                            .as_ref()
                            .and_then(|parent| self.ctor_ids.get(parent).copied())
                            .unwrap_or(0);
                        self.super_first = extends;
                        self.super_done = false;
                        let lowered = self.function(
                            &method.value,
                            "constructor".to_string(),
                            false,
                            FunctionKind::Constructor,
                        );
                        self.first_id = 0;
                        self.super_first = false;
                        let lowered = lowered?;
                        if extends && !self.super_done {
                            let message =
                                "the constructor of a subclass must start with `super(...)`";
                            return Err(self.error(method.span, message));
                        }
                        self.ctor_ids.insert(class_name.clone(), self.next_id);
                        constructor = Some(lowered);
                    }
                    js::MethodDefinitionKind::Method => {
                        self.check_member_modifiers(method, extends)?;
                        let name = self.member_name(&method.key, &mut names)?;
                        if matches!(
                            method
                                .value
                                .return_type
                                .as_ref()
                                .map(|r| &r.type_annotation),
                            Some(js::TSType::TSThisType(_))
                        ) {
                            // Under both names: a class that others extend has a second.
                            self.this_methods.insert((class_name.clone(), name.clone()));
                            self.this_methods.insert((written.clone(), name.clone()));
                        }
                        methods.push(self.method(method, name, FunctionKind::Method)?);
                    }
                    js::MethodDefinitionKind::Get | js::MethodDefinitionKind::Set => {
                        self.check_member_modifiers(method, extends)?;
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
        if let Some(base) = &error_base {
            let pos = self.position(id.span);
            self.error_members(node, base, pos, &mut fields)?;
            if constructor.is_none() {
                constructor = Some(self.error_constructor(pos));
            }
        }
        self.current_class = None;
        let (interfaces, applied) = self.implemented(node)?;
        let mut class = TypeDecl {
            type_params: Vec::new(),
            bounds: Vec::new(),
            parents: Vec::new(),
            implements: Vec::new(),
            implements_applied: Vec::new(),
            implementors: Vec::new(),
            error: self.error_classes.get(&written).cloned(),
            name: class_name.clone(),
            kind: TypeKind::Class,
            tag: None,
            tag_field: "kind".to_string(),
            tag_boolean: false,
            pos: self.position(id.span),
            fields,
            constructor,
            methods,
        };
        let name = id.name.to_string();
        if let Some(parent) = &parent {
            self.extend(node, &mut class, parent, &name)?;
        }
        self.base_of_current = None;
        self.leave_abstract(
            node,
            &mut class,
            parent.as_deref(),
            own_abstract,
            (&written, &name),
        )?;
        self.ctor_ids.entry(class_name.clone()).or_insert_with(|| 0);
        let ids = self.ctor_ids[&class_name];
        self.ctor_ids.insert(written.clone(), ids);
        class.implements_applied = applied;
        self.seal(node, &written, parent.as_deref(), class, interfaces)
    }

    /// `extends`: whether the class has a base, which `override` needs.
    pub(crate) fn check_member_modifiers(
        &self,
        method: &js::MethodDefinition,
        extends: bool,
    ) -> Lowered<()> {
        let unsupported = if method.optional {
            Some("optional methods are not supported")
        } else if method.r#override && !extends {
            Some(
                "this member cannot have an `override` modifier: its class does not extend another",
            )
        } else if !method.decorators.is_empty() {
            Some("decorators are not supported")
        } else if method.accessibility == Some(TSAccessibility::Protected) && method.r#static {
            Some("`protected` is not supported on `static` members")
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
        extends: bool,
    ) -> Lowered<Field> {
        let unsupported = if property.declare {
            Some("`declare` is not supported")
        } else if property.definite {
            Some("`!` declarations are not supported")
        } else if property.r#override && !extends {
            Some(
                "this member cannot have an `override` modifier: its class does not extend another",
            )
        } else if !property.decorators.is_empty() {
            Some("decorators are not supported")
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
            private: hidden(property.accessibility),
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
                private: hidden(written.accessibility),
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

impl Lowerer {
    /// `message` and `name`, which every error has: a class that extends one gets
    /// them as fields, unless it declares them itself.
    fn error_members(
        &self,
        node: &js::Class,
        base: &str,
        pos: crate::ast::Pos,
        fields: &mut Vec<Field>,
    ) -> Lowered<()> {
        let mut added = Vec::new();
        for (name, initial) in [("message", ""), ("name", base)] {
            if let Some(own) = fields.iter().find(|field| field.name == name) {
                if own.ty != Type::String {
                    let found = crate::ast::type_name(&own.ty);
                    let written = self.renamed.written(&self.error_name(node)).to_string();
                    let message = format!(
                        "class `{written}` incorrectly extends `{base}`: property `{name}` is \
                         `{found}`, not `string`"
                    );
                    return Err(self.error(node.span, message));
                }
                continue;
            }
            added.push(Field {
                name: name.to_string(),
                ty: Type::String,
                pos,
                readonly: false,
                private: false,
                initializer: Some(Expr {
                    pos,
                    kind: ExprKind::String(initial.encode_utf16().collect()),
                }),
            });
        }
        fields.splice(0..0, added);
        Ok(())
    }

    fn error_name(&self, node: &js::Class) -> String {
        let id = node.id.as_ref().expect("checked when registered");
        self.own_name(id.name.as_str())
    }

    /// The constructor that a class which extends `Error` and has none gets, as JS
    /// gives it: `constructor(message?: string) { this.message = message ?? ""; }`.
    fn error_constructor(&mut self, pos: crate::ast::Pos) -> Function {
        use crate::ast::{Nothing, Param};
        // Left out, `message` is `undefined`, as for a `?` parameter.
        let optional = Type::Nullable(Box::new(Type::String), Nothing::Undefined);
        let default = format!("__default{}", self.default_functions.len());
        self.default_functions.push(Function {
            name: default.clone(),
            type_params: Vec::new(),
            bounds: Vec::new(),
            exported: false,
            params: Vec::new(),
            return_type: optional.clone(),
            body: vec![Stmt {
                pos,
                kind: StmtKind::Return(Some(Expr {
                    pos,
                    kind: ExprKind::Undefined,
                })),
            }],
            pos,
            reassigned: HashSet::new(),
            captured: HashSet::new(),
            assigned_by_closures: HashSet::new(),
        });
        let expr = |kind| Expr { pos, kind };
        let text = |text: &str| expr(ExprKind::String(text.encode_utf16().collect()));
        let message = expr(ExprKind::Variable {
            id: 0,
            name: "message".to_string(),
        });
        Function {
            name: "constructor".to_string(),
            type_params: Vec::new(),
            bounds: Vec::new(),
            exported: false,
            params: vec![Param {
                id: 0,
                name: "message".to_string(),
                ty: optional,
                default: Some(default),
                rest: false,
            }],
            return_type: Type::Void,
            body: vec![Stmt {
                pos,
                kind: StmtKind::AssignField {
                    object: expr(ExprKind::This),
                    field: "message".to_string(),
                    op: AssignOp::Set,
                    value: expr(ExprKind::Coalesce {
                        left: Box::new(message),
                        right: Box::new(text("")),
                    }),
                },
            }],
            pos,
            reassigned: HashSet::new(),
            captured: HashSet::new(),
            assigned_by_closures: HashSet::new(),
        }
    }
}
