//! Lowers interfaces, `type` aliases of object types, and classes.

use std::collections::{HashMap, HashSet};

use oxc_ast::ast::{self as js, ClassElement, PropertyKey, TSAccessibility, TSSignature, TSType};
use oxc_span::{GetSpan, Span};

use crate::ast::{Field, Function, Method, TypeDecl, TypeKind};
use crate::lower::{FunctionKind, Lowered, Lowerer};

/// Names a type cannot have, because the generated Rust already uses them: its
/// own types, Rust's primitive types and the libraries it refers to.
const RESERVED_TYPES: &[&str] = &[
    "Array",
    "ArrayIter",
    "Box",
    "Captured",
    "Cell",
    "Field",
    // The enums generated for unions.
    "I32OrBoolean",
    "I32OrString",
    "I32OrStringOrBoolean",
    "Index",
    "NumberOrBoolean",
    "NumberOrString",
    "NumberOrStringOrBoolean",
    "Option",
    "Rc",
    "RefCell",
    "Result",
    "Self",
    "Str",
    "String",
    "StringOrBoolean",
    "Vec",
    "bool",
    "boolean",
    "char",
    "f128",
    "f16",
    "f32",
    "f64",
    "i128",
    "i16",
    "i32",
    "i64",
    "i8",
    "isize",
    "js_sys",
    "number",
    "std",
    "str",
    "string",
    "u128",
    "u16",
    "u32",
    "u64",
    "u8",
    "usize",
    "void",
    "wasm_bindgen",
];

/// A type declaration as `oxc` parsed it.
// `<'a, 'b>` are lifetimes: this only borrows nodes from the parsed tree.
pub(crate) enum TypeSource<'a, 'b> {
    Interface(&'b js::TSInterfaceDeclaration<'a>),
    Alias(&'b js::TSTypeAliasDeclaration<'a>),
    Class(&'b js::Class<'a>),
}

impl Lowerer {
    /// Records a type's name, before any type is lowered, so that types can refer
    /// to each other in any order.
    pub(crate) fn register_type(&mut self, source: &TypeSource) -> Lowered<()> {
        let (id, kind) = match source {
            TypeSource::Interface(node) => (&node.id, TypeKind::Interface),
            TypeSource::Alias(node) => (&node.id, TypeKind::Interface),
            TypeSource::Class(node) => {
                let Some(id) = &node.id else {
                    return Err(self.error(node.span, "classes must have a name"));
                };
                (id, TypeKind::Class)
            }
        };
        let name = id.name.as_str();
        self.check_name(name, id.span)?;
        if RESERVED_TYPES.contains(&name) {
            return Err(self.error(id.span, format!("`{name}` is a reserved type name")));
        }
        if kind == TypeKind::Class && self.function_names.contains(name) {
            return Err(self.error(id.span, format!("`{name}` is declared twice")));
        }
        if self.types.insert(name.to_string(), kind).is_some() {
            return Err(self.error(id.span, format!("type `{name}` is declared twice")));
        }
        Ok(())
    }

    pub(crate) fn type_declaration(&mut self, source: &TypeSource) -> Lowered<TypeDecl> {
        match source {
            TypeSource::Interface(node) => {
                if node.type_parameters.is_some() {
                    return Err(self.error(node.span, "generic types are not supported yet"));
                }
                if !node.extends.is_empty() {
                    return Err(self.error(node.span, "`extends` is not supported yet"));
                }
                if node.declare {
                    return Err(self.error(node.span, "`declare` is not supported"));
                }
                self.object_type(node.id.name.as_str(), node.id.span, &node.body.body)
            }
            TypeSource::Alias(node) => {
                if node.type_parameters.is_some() {
                    return Err(self.error(node.span, "generic types are not supported yet"));
                }
                let TSType::TSTypeLiteral(literal) = &node.type_annotation else {
                    return Err(self.error(
                        node.span,
                        "only object types can be named with `type` so far",
                    ));
                };
                self.object_type(node.id.name.as_str(), node.id.span, &literal.members)
            }
            TypeSource::Class(node) => self.class(node),
        }
    }

    fn object_type(
        &mut self,
        name: &str,
        span: Span,
        members: &[TSSignature],
    ) -> Lowered<TypeDecl> {
        let mut fields = Vec::new();
        let mut names = HashSet::new();
        for member in members {
            let TSSignature::TSPropertySignature(property) = member else {
                return Err(self.error(
                    member.span(),
                    "interfaces can only declare properties so far",
                ));
            };
            if property.optional {
                return Err(self.error(property.span, "optional properties are not supported yet"));
            }
            let field_name = self.member_name(&property.key, &mut names)?;
            let Some(annotation) = &property.type_annotation else {
                return Err(self.error(
                    property.span,
                    format!("property `{field_name}` needs a type annotation"),
                ));
            };
            fields.push(Field {
                ty: self.value_type(&annotation.type_annotation)?,
                name: field_name,
                pos: self.position(property.span),
                readonly: property.readonly,
                private: false,
                initializer: None,
            });
        }
        Ok(TypeDecl {
            name: name.to_string(),
            kind: TypeKind::Interface,
            pos: self.position(span),
            fields,
            constructor: None,
            methods: Vec::new(),
        })
    }

    /// The name of a property, field or method. Each may be used only once.
    fn member_name(&self, key: &PropertyKey, taken: &mut HashSet<String>) -> Lowered<String> {
        let PropertyKey::StaticIdentifier(id) = key else {
            let message = if matches!(key, PropertyKey::PrivateIdentifier(_)) {
                "`#` names are not supported: use `private`"
            } else {
                "member names must be plain names"
            };
            return Err(self.error(key.span(), message));
        };
        let name = id.name.as_str();
        self.check_name(name, id.span)?;
        if !taken.insert(name.to_string()) {
            return Err(self.error(id.span, format!("`{name}` is declared twice")));
        }
        Ok(name.to_string())
    }

    fn class(&mut self, node: &js::Class) -> Lowered<TypeDecl> {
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
        let class_name = id.name.as_str();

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

        let mut fields = Vec::new();
        let mut methods = Vec::new();
        let mut constructor = None;
        let mut names = HashSet::new();
        for element in &node.body.body {
            match element {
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
        Ok(TypeDecl {
            name: class_name.to_string(),
            kind: TypeKind::Class,
            pos: self.position(id.span),
            fields,
            constructor,
            methods,
        })
    }

    fn check_member_modifiers(&self, method: &js::MethodDefinition) -> Lowered<()> {
        let unsupported = if method.r#static {
            Some("static members are not supported yet")
        } else if method.optional {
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

    fn class_field(
        &mut self,
        property: &js::PropertyDefinition,
        name: String,
        constructor_params: Option<&js::FormalParameters>,
    ) -> Lowered<Field> {
        let unsupported = if property.r#static {
            Some("static members are not supported yet")
        } else if property.declare {
            Some("`declare` is not supported")
        } else if property.definite {
            Some("`!` declarations are not supported")
        } else if property.optional {
            Some("optional fields are not supported yet")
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
        let ty = self.value_type(&annotation.type_annotation)?;
        let initializer = match &property.value {
            Some(value) => {
                // TS forbids an initializer to use a constructor parameter's name.
                // Declaring them here, never initialized, rejects such a use.
                self.next_id = 0;
                self.scopes.push(HashMap::new());
                for param in constructor_params.into_iter().flat_map(|p| &p.items) {
                    if let js::BindingPattern::BindingIdentifier(id) = &param.pattern {
                        self.declare(id.name.as_str(), false, id.span)?;
                    }
                }
                let value = self.expression(value)?;
                self.scopes.pop();
                Some(value)
            }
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
