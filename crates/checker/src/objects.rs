//! Checking interfaces, classes and everything done with objects.
//!
//! Types match by name: two interfaces with the same properties are still
//! different types.
//!
//! A Rust value cannot exist half built. So a constructor must give every field a
//! value before it may use `this` for anything else. Until then, each field is
//! held in a local variable.

use std::collections::{HashMap, HashSet};

use tsrs_frontend::ast::{self, AssignOp, ExprKind, Pos, Property, StmtKind, Type, TypeKind};

use crate::{Checker, Place, Signature, type_name, typed};

/// What code outside a type declaration needs to know about it.
pub(crate) struct TypeInfo {
    kind: TypeKind,
    fields: Vec<FieldInfo>,
    methods: HashMap<String, MethodInfo>,
    constructor_params: Vec<Type>,
}

#[derive(Clone)]
struct FieldInfo {
    name: String,
    ty: Type,
    readonly: bool,
    private: bool,
}

#[derive(Clone)]
struct MethodInfo {
    private: bool,
    signature: Signature,
}

/// The state of the constructor being checked.
pub(crate) struct Construction {
    /// Fields without a value so far. Empty once `this` exists.
    unset: HashSet<String>,
    /// Set once `this` has been created.
    complete: bool,
    /// Locals standing in for fields that are assigned a second time.
    changed: HashSet<String>,
}

pub(crate) fn type_infos(declarations: &[ast::TypeDecl]) -> HashMap<String, TypeInfo> {
    declarations
        .iter()
        .map(|declaration| {
            let info = TypeInfo {
                kind: declaration.kind,
                fields: declaration
                    .fields
                    .iter()
                    .map(|field| FieldInfo {
                        name: field.name.clone(),
                        ty: field.ty.clone(),
                        readonly: field.readonly,
                        private: field.private,
                    })
                    .collect(),
                methods: declaration
                    .methods
                    .iter()
                    .map(|method| {
                        let function = &method.function;
                        let info = MethodInfo {
                            private: method.private,
                            signature: Signature {
                                params: param_types(function),
                                return_type: function.return_type.clone(),
                            },
                        };
                        (function.name.clone(), info)
                    })
                    .collect(),
                constructor_params: declaration
                    .constructor
                    .as_ref()
                    .map_or(Vec::new(), param_types),
            };
            (declaration.name.clone(), info)
        })
        .collect()
}

fn param_types(function: &ast::Function) -> Vec<Type> {
    function
        .params
        .iter()
        .map(|param| param.ty.clone())
        .collect()
}

/// The local variable that holds a field while a constructor runs.
fn field_local(field: &str) -> String {
    format!("__this_{field}")
}

impl Checker {
    pub(crate) fn type_declaration(&mut self, declaration: &ast::TypeDecl) -> typed::TypeDecl {
        let is_class = declaration.kind == TypeKind::Class;
        self.class = is_class.then(|| declaration.name.clone());
        let constructor = is_class.then(|| self.constructor(declaration));
        let methods = declaration
            .methods
            .iter()
            .map(|method| self.function(&method.function))
            .collect();
        self.class = None;
        typed::TypeDecl {
            name: declaration.name.clone(),
            line: declaration.pos.line,
            fields: declaration
                .fields
                .iter()
                .map(|field| typed::Field {
                    name: field.name.clone(),
                    ty: field.ty.clone(),
                    line: field.pos.line,
                })
                .collect(),
            constructor,
            methods,
        }
    }

    /// Builds the function that creates an instance: field initializers, then the
    /// constructor body.
    fn constructor(&mut self, declaration: &ast::TypeDecl) -> typed::Function {
        let written = declaration.constructor.as_ref();
        match written {
            Some(function) => self.enter(function),
            None => {
                self.variables.clear();
                self.reassigned.clear();
                self.narrowed.clear();
                self.shared.clear();
                self.assigned_by_closures.clear();
            }
        }
        self.function_name = "a constructor".to_string();
        self.return_type = Type::Void;
        self.constructor = Some(Construction {
            unset: declaration
                .fields
                .iter()
                .filter(|field| field.initializer.is_none())
                .map(|field| field.name.clone())
                .collect(),
            complete: false,
            changed: HashSet::new(),
        });
        let pos = written.map_or(declaration.pos, |function| function.pos);

        let mut body = Vec::new();
        for field in &declaration.fields {
            if let Some(initializer) = &field.initializer
                && let Some(value) = self.expect(initializer, &field.ty)
            {
                body.push(local(field.pos.line, &field.name, &field.ty, value));
            }
        }
        self.complete_if_ready(declaration, pos.line, &mut body);

        for statement in written.map_or(&[][..], |function| &function.body) {
            // `this.field = value` directly in the body gives a field its first
            // value.
            if let StmtKind::AssignField {
                object,
                field,
                op: AssignOp::Set,
                value,
            } = &statement.kind
                && matches!(object.kind, ExprKind::This)
                && self.is_unset(field)
            {
                let ty = self.field_type(&declaration.name, field);
                if let Some(value) = self.expect(value, &ty) {
                    body.push(local(statement.pos.line, field, &ty, value));
                }
                if let Some(construction) = &mut self.constructor {
                    construction.unset.remove(field);
                }
                self.complete_if_ready(declaration, statement.pos.line, &mut body);
                continue;
            }
            body.extend(self.statement(statement));
        }

        let construction = self.constructor.take().expect("set above");
        // In declaration order, so the errors come out the same every time.
        for field in &declaration.fields {
            if construction.unset.contains(&field.name) {
                let message = if written.is_some() {
                    format!("field `{}` is never set in the constructor", field.name)
                } else {
                    format!(
                        "field `{}` needs an initial value, or a constructor that sets it",
                        field.name
                    )
                };
                self.fail::<()>(pos, message);
            }
        }
        // Only now is it known which stand-ins change after their first value.
        for statement in &mut body {
            if let typed::StmtKind::Let { name, mutable, .. } = &mut statement.kind
                && construction.changed.contains(name)
            {
                *mutable = true;
            }
        }
        let class = Type::Object(declaration.name.clone());
        body.push(typed::Stmt {
            line: pos.line,
            kind: typed::StmtKind::Return(Some(typed::Expr {
                ty: class.clone(),
                kind: typed::ExprKind::This,
            })),
        });
        typed::Function {
            name: "new".to_string(),
            exported: false,
            params: written.map_or(Vec::new(), |function| self.params(&function.params)),
            return_type: class,
            body,
            line: pos.line,
        }
    }

    /// Once every field has a value, creates `this`.
    fn complete_if_ready(
        &mut self,
        declaration: &ast::TypeDecl,
        line: usize,
        body: &mut Vec<typed::Stmt>,
    ) {
        let Some(construction) = &mut self.constructor else {
            return;
        };
        if construction.complete || !construction.unset.is_empty() {
            return;
        }
        construction.complete = true;
        let fields = declaration
            .fields
            .iter()
            .map(|field| {
                let value = typed::Expr {
                    ty: field.ty.clone(),
                    kind: typed::ExprKind::Variable(field_local(&field.name)),
                };
                (field.name.clone(), value)
            })
            .collect();
        body.push(typed::Stmt {
            line,
            kind: typed::StmtKind::Construct {
                class: declaration.name.clone(),
                fields,
            },
        });
    }

    /// Is this a constructor that has not created `this` yet?
    pub(crate) fn building(&self) -> bool {
        self.constructor
            .as_ref()
            .is_some_and(|construction| !construction.complete)
    }

    fn is_unset(&self, field: &str) -> bool {
        self.constructor
            .as_ref()
            .is_some_and(|construction| construction.unset.contains(field))
    }

    fn field_type(&self, type_name: &str, field: &str) -> Type {
        let fields = &self.types[type_name].fields;
        let found = fields.iter().find(|info| info.name == field);
        found.expect("the field exists").ty.clone()
    }

    /// A field of a type, checking that it may be used here.
    fn find_field(&mut self, pos: Pos, owner: &str, field: &str) -> Option<FieldInfo> {
        let info = &self.types[owner];
        let found = info.fields.iter().find(|info| info.name == field).cloned();
        let Some(found) = found else {
            if info.methods.contains_key(field) {
                return self.fail(pos, format!("`{field}` is a method and can only be called"));
            }
            return self.fail(
                pos,
                format!("property `{field}` does not exist on `{owner}`"),
            );
        };
        if found.private && self.class.as_deref() != Some(owner) {
            return self.fail(pos, format!("`{field}` is private to `{owner}`"));
        }
        Some(found)
    }

    pub(crate) fn this(&mut self, pos: Pos) -> Option<typed::Expr> {
        if self.building() {
            return self.fail(pos, "`this` cannot be used until every field has a value");
        }
        let class = self.class.clone().expect("the frontend allows `this` here");
        Some(typed::Expr {
            ty: Type::Object(class),
            kind: typed::ExprKind::This,
        })
    }

    /// `object.property`
    pub(crate) fn member(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        property: &str,
    ) -> Option<typed::Expr> {
        // Before `this` exists, `this.field` reads the stand-in local.
        if matches!(object.kind, ExprKind::This) && self.building() {
            let class = self.class.clone().expect("in a constructor");
            let field = self.find_field(pos, &class, property)?;
            if self.is_unset(property) {
                return self.fail(
                    pos,
                    format!("field `{property}` is read before it has a value"),
                );
            }
            return Some(typed::Expr {
                ty: field.ty,
                kind: typed::ExprKind::Variable(field_local(property)),
            });
        }
        let object_ast = object;
        let object = self.value(object, None)?;
        match &object.ty {
            Type::Nullable(_) => self.may_be_null(object_ast, &object.ty),
            Type::String | Type::Array(_) if property == "length" => Some(typed::Expr {
                ty: Type::I32,
                kind: typed::ExprKind::Length(Box::new(object)),
            }),
            Type::Object(owner) => {
                let field = self.find_field(pos, &owner.clone(), property)?;
                Some(typed::Expr {
                    ty: field.ty,
                    kind: typed::ExprKind::Field {
                        object: Box::new(object),
                        field: property.to_string(),
                    },
                })
            }
            Type::Union(_) => {
                let found = type_name(&object.ty);
                let message = format!("property `{property}` does not exist on `{found}`");
                let needed = (property == "length").then_some(&Type::String);
                self.needs_narrowing(pos, object_ast, message, needed)
            }
            other => {
                let found = type_name(other);
                self.fail(
                    pos,
                    format!("property `{property}` does not exist on `{found}`"),
                )
            }
        }
    }

    pub(crate) fn field_assignment(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        field: &str,
        op: AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let place = Place::Field(field.to_string());
        let on_this = matches!(object.kind, ExprKind::This);
        if on_this && self.building() {
            let class = self.class.clone().expect("in a constructor");
            let info = self.find_field(pos, &class, field)?;
            if self.is_unset(field) {
                if op != AssignOp::Set {
                    return self.fail(
                        pos,
                        format!("field `{field}` is read before it has a value"),
                    );
                }
                // Reported once: do not also complain that it is never set.
                if let Some(construction) = &mut self.constructor {
                    construction.unset.remove(field);
                }
                return self.fail_with_help(
                    pos,
                    format!(
                        "field `{field}` must get its first value directly in the constructor, \
                         not inside a block, `if` or loop"
                    ),
                    "give it a value first, then change it",
                );
            }
            let name = field_local(field);
            if let Some(construction) = &mut self.constructor {
                construction.changed.insert(name.clone());
            }
            let value = self.assigned_value(pos, &info.ty, &place, op, value)?;
            return Some(typed::StmtKind::Assign {
                name,
                shared: false,
                op,
                value,
            });
        }

        let object_ast = object;
        let Some(object) = self.value(object, None) else {
            // Still look for mistakes in the value.
            self.value(value, None);
            return None;
        };
        if matches!(object.ty, Type::Nullable(_)) {
            return self.may_be_null(object_ast, &object.ty);
        }
        let Type::Object(owner) = object.ty.clone() else {
            let found = type_name(&object.ty);
            let message = if field == "length" {
                format!("`length` of a `{found}` cannot be assigned")
            } else {
                format!("property `{field}` does not exist on `{found}`")
            };
            return self.fail(pos, message);
        };
        let info = self.find_field(pos, &owner, field)?;
        // A constructor may still set its own `readonly` fields.
        if info.readonly && !(on_this && self.constructor.is_some()) {
            return self.fail(pos, format!("`{field}` is readonly"));
        }
        let value = self.assigned_value(pos, &info.ty, &place, op, value)?;
        Some(typed::StmtKind::AssignField {
            object,
            field: field.to_string(),
            op,
            value,
        })
    }

    pub(crate) fn object_literal(
        &mut self,
        pos: Pos,
        properties: &[Property],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let name = match expected {
            Some(Type::Object(name)) => name.clone(),
            Some(other) => {
                let found = type_name(other);
                return self.fail(pos, format!("expected `{found}`, found an object"));
            }
            None => {
                return self.fail_with_help(
                    pos,
                    "cannot tell what type this object is",
                    "give it a type, such as `const point: Point = { ... }`",
                );
            }
        };
        if self.types[&name].kind == TypeKind::Class {
            return self.fail(
                pos,
                format!("`{name}` is a class: create it with `new {name}(...)`"),
            );
        }
        let fields = self.types[&name].fields.clone();
        let mut given = HashSet::new();
        // Check every property before giving up on any of them.
        let mut checked = Vec::new();
        for property in properties {
            let property_name = &property.name;
            let Some(field) = fields.iter().find(|field| field.name == *property_name) else {
                self.fail::<()>(
                    property.pos,
                    format!("`{name}` has no property `{property_name}`"),
                );
                checked.push(None);
                continue;
            };
            if !given.insert(property_name.clone()) {
                self.fail::<()>(
                    property.pos,
                    format!("property `{property_name}` is given twice"),
                );
                checked.push(None);
                continue;
            }
            let value = self.expect(&property.value, &field.ty);
            checked.push(value.map(|value| (property_name.clone(), value)));
        }
        let missing: Vec<String> = fields
            .iter()
            .filter(|field| !given.contains(&field.name))
            .map(|field| format!("`{}`", field.name))
            .collect();
        if !missing.is_empty() {
            return self.fail(
                pos,
                format!("this `{name}` is missing {}", missing.join(", ")),
            );
        }
        Some(typed::Expr {
            ty: Type::Object(name.clone()),
            kind: typed::ExprKind::ObjectLiteral {
                name,
                fields: checked.into_iter().collect::<Option<Vec<_>>>()?,
            },
        })
    }

    pub(crate) fn new_object(
        &mut self,
        pos: Pos,
        class: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let params = self.types[class].constructor_params.clone();
        let args = self.arguments(pos, class, &params, args)?;
        Some(typed::Expr {
            ty: Type::Object(class.to_string()),
            kind: typed::ExprKind::New {
                class: class.to_string(),
                args,
            },
        })
    }

    /// A call to a method that a class declares.
    pub(crate) fn own_method_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        owner: &str,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let info = &self.types[owner];
        let Some(found) = info.methods.get(method).cloned() else {
            if info.fields.iter().any(|field| field.name == method) {
                // A field that holds a function can be called like a method.
                let field = self.find_field(pos, owner, method)?;
                let value = typed::Expr {
                    ty: field.ty,
                    kind: typed::ExprKind::Field {
                        object: Box::new(object),
                        field: method.to_string(),
                    },
                };
                return self.apply_value(pos, method, value, args);
            }
            return self.fail(
                pos,
                format!("method `{method}` does not exist on `{owner}`"),
            );
        };
        if found.private && self.class.as_deref() != Some(owner) {
            return self.fail(pos, format!("`{method}` is private to `{owner}`"));
        }
        let args = self.arguments(pos, method, &found.signature.params, args)?;
        Some(typed::Expr {
            ty: found.signature.return_type,
            kind: typed::ExprKind::MethodCall {
                object: Box::new(object),
                method: method.to_string(),
                args,
            },
        })
    }
}

/// `let __this_field = value;`
fn local(line: usize, field: &str, ty: &Type, value: typed::Expr) -> typed::Stmt {
    typed::Stmt {
        line,
        kind: typed::StmtKind::Let {
            name: field_local(field),
            ty: ty.clone(),
            mutable: false,
            shared: false,
            value,
        },
    }
}
