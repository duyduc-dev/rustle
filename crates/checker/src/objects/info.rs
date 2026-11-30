//! What is known about each object type.

use crate::state::Checker;
use crate::state::Signature;
use std::collections::HashMap;
use tsrs_frontend::ast::{self, Pos, Type, TypeKind};

/// What code outside a type declaration needs to know about it.
pub(crate) struct TypeInfo {
    pub(crate) kind: TypeKind,
    pub(crate) tag: Option<String>,
    pub(crate) fields: Vec<FieldInfo>,
    pub(crate) methods: HashMap<String, MethodInfo>,
    pub(crate) constructor: Signature,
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
                            signature: signature_of(function),
                        };
                        (function.name.clone(), info)
                    })
                    .collect(),
                constructor: declaration.constructor.as_ref().map_or_else(
                    || Signature {
                        params: Vec::new(),
                        defaults: Vec::new(),
                        return_type: Type::Void,
                    },
                    signature_of,
                ),
            };
            (declaration.name.clone(), info)
        })
        .collect()
}

/// What a call of the function needs to know.
pub(crate) fn signature_of(function: &ast::Function) -> Signature {
    let params = &function.params;
    Signature {
        params: params.iter().map(|param| param.ty.clone()).collect(),
        defaults: params.iter().filter_map(|p| p.default.clone()).collect(),
        return_type: function.return_type.clone(),
    }
}

impl Checker {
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
