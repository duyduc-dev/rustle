//! What is known about each object type.

use crate::objects::AccessorInfo;
use crate::state::Checker;
use crate::state::Signature;
use std::collections::HashMap;
use tsrs_frontend::ast::{self, Pos, Type, TypeKind};

/// What code outside a type declaration needs to know about it.
pub(crate) struct TypeInfo {
    pub(crate) kind: TypeKind,
    pub(crate) tag: Option<String>,
    pub(crate) tag_field: String,
    pub(crate) tag_boolean: bool,
    pub(crate) fields: Vec<FieldInfo>,
    pub(crate) methods: HashMap<String, MethodInfo>,
    /// The methods with type parameters of their own, as written: a call asks for
    /// a copy for its types.
    pub(crate) generic_methods: HashMap<String, ast::Method>,
    /// The properties with a getter or a setter, by name.
    pub(crate) accessors: HashMap<String, AccessorInfo>,
    pub(crate) constructor: Signature,
    /// For a class: the interfaces it implements.
    pub(crate) implements: Vec<String>,
    /// An interface that classes implement or other interfaces extend.
    pub(crate) is_trait: bool,
    /// A class that extends `Error`.
    pub(crate) error: bool,
}

#[derive(Clone)]
pub(crate) struct FieldInfo {
    pub(crate) name: String,
    pub(crate) ty: Type,
    pub(crate) readonly: bool,
    pub(crate) private: bool,
}

#[derive(Clone)]
pub(crate) struct MethodInfo {
    pub(crate) private: bool,
    pub(crate) signature: Signature,
}

pub(crate) fn type_infos(declarations: &[ast::TypeDecl]) -> HashMap<String, TypeInfo> {
    declarations
        .iter()
        .map(|declaration| {
            let info = TypeInfo {
                kind: declaration.kind,
                tag: declaration.tag.clone(),
                tag_field: declaration.tag_field.clone(),
                tag_boolean: declaration.tag_boolean,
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
                    .filter(|method| method.accessor.is_none())
                    .filter(|method| method.function.type_params.is_empty())
                    .map(|method| (method.function.name.clone(), info_of(method)))
                    // What a trait says a value can do are methods as well.
                    .chain(trait_methods(declaration))
                    .collect(),
                generic_methods: declaration
                    .methods
                    .iter()
                    .filter(|method| !method.function.type_params.is_empty())
                    .map(|method| (method.function.name.clone(), method.clone()))
                    .collect(),
                accessors: accessors_of(declaration),
                constructor: declaration.constructor.as_ref().map_or_else(
                    || Signature {
                        params: Vec::new(),
                        defaults: Vec::new(),
                        rest: false,
                        return_type: Type::Void,
                    },
                    signature_of,
                ),
                implements: declaration.implements.clone(),
                is_trait: declaration.is_trait(),
                error: declaration.error.is_some(),
            };
            (declaration.name.clone(), info)
        })
        .collect()
}

/// The members of an interface that classes implement that hold a function.
fn trait_methods(declaration: &ast::TypeDecl) -> Vec<(String, MethodInfo)> {
    if !declaration.is_trait() {
        return Vec::new();
    }
    declaration
        .fields
        .iter()
        .filter_map(|field| {
            let Type::Function { params, returns } = &field.ty else {
                return None;
            };
            let signature = Signature {
                params: params.clone(),
                defaults: Vec::new(),
                rest: false,
                return_type: (**returns).clone(),
            };
            let info = MethodInfo {
                private: false,
                signature,
            };
            Some((field.name.clone(), info))
        })
        .collect()
}

fn info_of(method: &ast::Method) -> MethodInfo {
    MethodInfo {
        private: method.private,
        signature: signature_of(&method.function),
    }
}

fn accessors_of(declaration: &ast::TypeDecl) -> HashMap<String, AccessorInfo> {
    let mut found: HashMap<String, AccessorInfo> = HashMap::new();
    for method in &declaration.methods {
        let Some(accessor) = &method.accessor else {
            continue;
        };
        let entry = found.entry(accessor.property.clone()).or_default();
        if accessor.setter {
            entry.set = Some((method.function.name.clone(), info_of(method)));
        } else {
            entry.get = Some(info_of(method));
        }
    }
    found
}

/// What a call of the function needs to know.
pub(crate) fn signature_of(function: &ast::Function) -> Signature {
    let params = &function.params;
    Signature {
        params: params.iter().map(|param| param.ty.clone()).collect(),
        defaults: params.iter().filter_map(|p| p.default.clone()).collect(),
        rest: params.last().is_some_and(|param| param.rest),
        return_type: function.return_type.clone(),
    }
}

impl Checker {
    /// Is this an interface that classes implement, so that a value of it is any of
    /// them?
    pub(crate) fn is_trait(&self, name: &str) -> bool {
        self.types.get(name).is_some_and(|info| info.is_trait)
    }

    pub(crate) fn field_type(&self, type_name: &str, field: &str) -> Type {
        let fields = &self.types[type_name].fields;
        let found = fields.iter().find(|info| info.name == field);
        found.expect("the field exists").ty.clone()
    }

    /// A field of a type, checking that it may be used here.
    pub(crate) fn find_field(&mut self, pos: Pos, owner: &str, field: &str) -> Option<FieldInfo> {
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
}
