//! An object literal that no type is written for: its type is its shape.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{ExprKind, Field, Pos, Property, Type, TypeDecl, TypeKind};

/// How far the fields of a literal are `readonly`.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Freeze {
    No,
    /// `Object.freeze({ ... })`: its own fields.
    Shallow,
    /// `{ ... } as const`: and what is inside them.
    Deep,
}

impl Checker {
    /// `{ a: 1, b: "x" }` where nothing says what it is. It is an interface of its
    /// own, made up from the types of the values, and the same for the same
    /// fields. The values are then checked again, against it.
    pub(crate) fn anonymous_literal(
        &mut self,
        pos: Pos,
        properties: &[Property],
    ) -> Option<typed::Expr> {
        self.shaped_literal(pos, properties, Freeze::No)
    }

    /// The same, for `{ ... } as const` when `frozen`: the fields are `readonly`,
    /// and each value keeps the literal type it has (`"fast"`, a list that cannot
    /// change, an object that cannot change).
    pub(crate) fn shaped_literal(
        &mut self,
        pos: Pos,
        properties: &[Property],
        freeze: Freeze,
    ) -> Option<typed::Expr> {
        let frozen = freeze != Freeze::No;
        let unknown = |this: &mut Checker, pos: Pos| {
            this.fail_with_help(
                pos,
                "cannot tell what type this object is",
                "give it a type, such as `const point: Point = { ... }`",
            )
        };
        if properties
            .iter()
            .any(|p| p.name == "..." || p.computed.is_some())
        {
            return unknown(self, pos);
        }
        // Every value is checked before giving up on any of them.
        let mut fields: Vec<Field> = Vec::new();
        let mut failed = false;
        for property in properties {
            // `Object.freeze` keeps the literal of a text or number, as `as const`
            // does, but leaves an object or list inside as it is.
            let scalar = matches!(
                property.value.kind,
                ExprKind::String(_) | ExprKind::Number(_) | ExprKind::Boolean(_)
            );
            let value = if freeze == Freeze::Deep || (frozen && scalar) {
                self.as_const(&property.value, None)
            } else {
                self.value(&property.value, None)
            };
            let Some(value) = value else {
                failed = true;
                continue;
            };
            if fields.iter().any(|field| field.name == property.name) {
                let message = format!("property `{}` is given twice", property.name);
                self.fail::<()>(property.pos, message);
                failed = true;
                continue;
            }
            fields.push(Field {
                name: property.name.clone(),
                ty: value.ty,
                pos: property.pos,
                readonly: frozen,
                private: false,
                initializer: None,
            });
        }
        if failed {
            return None;
        }
        let name = self.shape_of(pos, fields);
        self.object_literal(pos, properties, Some(&Type::Object(name)))
    }

    /// The interface for these fields, made if it is new.
    fn shape_of(&mut self, pos: Pos, fields: Vec<Field>) -> String {
        let key = fields
            .iter()
            .map(|field| {
                let readonly = if field.readonly { "readonly " } else { "" };
                format!("{readonly}{}:{}", field.name, self.shape_text(&field.ty))
            })
            .collect::<Vec<_>>()
            .join("; ");
        if let Some(name) = self.literal_shapes.get(&key) {
            return name.clone();
        }
        let name = format!("__Lit{}", self.literal_shapes.len() + 1);
        self.literal_shapes.insert(key.clone(), name.clone());
        let shown = fields
            .iter()
            .map(|field| {
                let readonly = if field.readonly { "readonly " } else { "" };
                format!("{readonly}{}: {}", field.name, self.shape_text(&field.ty))
            })
            .collect::<Vec<_>>()
            .join("; ");
        self.shapes_written
            .push((name.clone(), format!("{{ {shown} }}")));
        let declaration = TypeDecl {
            fields,
            name: name.clone(),
            kind: TypeKind::Interface,
            tag: None,
            tag_field: "kind".to_string(),
            tag_boolean: false,
            type_params: Vec::new(),
            bounds: Vec::new(),
            parents: Vec::new(),
            implements: Vec::new(),
            implements_applied: Vec::new(),
            implementors: Vec::new(),
            error: None,
            pos,
            constructor: None,
            methods: Vec::new(),
        };
        self.types
            .extend(crate::objects::type_infos(std::slice::from_ref(
                &declaration,
            )));
        self.pending_types.push(declaration);
        name
    }

    /// A type as it is written in a message: a shape of this kind by its fields.
    fn shape_text(&self, ty: &Type) -> String {
        match ty {
            Type::Object(name) => match self.shapes_written.iter().find(|(made, _)| made == name) {
                Some((_, shown)) => shown.clone(),
                None => name.clone(),
            },
            Type::Array(inner, _) => format!("{}[]", self.shape_text(inner)),
            other => type_name(other),
        }
    }
}
