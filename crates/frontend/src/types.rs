//! Lowers interfaces, `type` aliases of object types, and classes.

use std::collections::{HashMap, HashSet};

use oxc_ast::ast::{self as js, ClassElement, PropertyKey, TSAccessibility, TSSignature, TSType};
use oxc_span::{GetSpan, Span};

use crate::ast::{Field, Function, Method, Type, TypeDecl, TypeKind};
use crate::lower::{FunctionKind, Lowered, Lowerer};

/// Names a type cannot have, because the generated Rust already uses them: its
/// own types, Rust's primitive types and the libraries it refers to.
const RESERVED_TYPES: &[&str] = &[
    "Array",
    "ArrayIter",
    "Box",
    "Captured",
    "Cell",
    "Chained",
    "Field",
    "HTMLElement",
    "HTMLInputElement",
    // The enums generated for unions.
    "I32OrBoolean",
    "I32OrString",
    "I32OrStringOrBoolean",
    "Index",
    "KeyboardEvent",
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

/// Names that already mean a type.
const BUILT_IN_TYPES: &[&str] = &[
    "Array",
    "HTMLElement",
    "HTMLInputElement",
    "KeyboardEvent",
    "boolean",
    "i32",
    "number",
    "string",
    "void",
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
            // `type X = { ... }` declares an object type, like an interface.
            // Anything else is another name for a type.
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
        // A name for another type does not appear in the generated Rust, unless
        // it names a union of objects, which is checked once that is known.
        let only_names = matches!(source, TypeSource::Alias(node)
            if !matches!(node.type_annotation, TSType::TSTypeLiteral(_)));
        let reserved = if only_names {
            BUILT_IN_TYPES
        } else {
            RESERVED_TYPES
        };
        if reserved.contains(&name) {
            return Err(self
                .error(id.span, format!("`{name}` is a reserved type name"))
                .with_help("the generated Rust already uses this name: pick another"));
        }
        if kind == TypeKind::Class && self.function_names.contains(name) {
            return Err(self.error(id.span, format!("`{name}` is declared twice")));
        }
        if self.types.contains_key(name) || self.pending_aliases.contains(name) {
            return Err(self.error(id.span, format!("type `{name}` is declared twice")));
        }
        let members = match source {
            TypeSource::Alias(node) => match &node.type_annotation {
                TSType::TSTypeLiteral(literal) => Some(&literal.members),
                _ => {
                    self.pending_aliases.insert(name.to_string());
                    return Ok(());
                }
            },
            TypeSource::Interface(node) => Some(&node.body.body),
            TypeSource::Class(_) => None,
        };
        self.types.insert(name.to_string(), kind);
        // Needed before any union is looked at.
        if let Some(tag) = members.and_then(|members| members.iter().find_map(kind_tag)) {
            self.tags.insert(name.to_string(), tag);
        }
        Ok(())
    }

    /// Works out what every `type` name stands for. One may use another that
    /// comes later, so this goes round until nothing more can be worked out.
    pub(crate) fn resolve_aliases(&mut self, sources: &[TypeSource]) -> Lowered<()> {
        while !self.pending_aliases.is_empty() {
            let mut progressed = false;
            let mut stuck = None;
            for source in sources {
                let TypeSource::Alias(node) = source else {
                    continue;
                };
                let name = node.id.name.as_str();
                if !self.pending_aliases.contains(name) {
                    continue;
                }
                if node.type_parameters.is_some() {
                    return Err(self.error(node.span, "generic types are not supported yet"));
                }
                self.waiting.set(false);
                match self.value_type(&node.type_annotation) {
                    Ok(ty) => {
                        if matches!(without_null(&ty), Type::Tagged(_))
                            && RESERVED_TYPES.contains(&name)
                        {
                            let message = format!("`{name}` is a reserved type name");
                            let help = "the generated Rust already uses this name: pick another";
                            return Err(self.error(node.id.span, message).with_help(help));
                        }
                        if let Type::Tagged(members) = without_null(&ty)
                            && !self.union_names.iter().any(|(_, known)| known == members)
                        {
                            self.union_names.push((name.to_string(), members.clone()));
                        }
                        self.pending_aliases.remove(name);
                        self.aliases.insert(name.to_string(), ty);
                        progressed = true;
                    }
                    // It uses a name that is not worked out yet.
                    Err(_) if self.waiting.get() => stuck = Some((node.id.span, name)),
                    Err(error) => return Err(error),
                }
            }
            if !progressed && let Some((span, name)) = stuck {
                return Err(self
                    .error(span, format!("type `{name}` refers to itself"))
                    .with_help("only an object type can contain itself, in a property"));
            }
        }
        Ok(())
    }

    /// `None` for a `type` that only names another type.
    pub(crate) fn type_declaration(&mut self, source: &TypeSource) -> Lowered<Option<TypeDecl>> {
        let declaration = match source {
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
                    return Ok(None);
                };
                self.object_type(node.id.name.as_str(), node.id.span, &literal.members)
            }
            TypeSource::Class(node) => self.class(node),
        };
        declaration.map(Some)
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
            if literal_string(&annotation.type_annotation).is_some() {
                if field_name != "kind" {
                    return Err(self.error(
                        annotation.type_annotation.span(),
                        "only a property named `kind` can have a literal type",
                    ));
                }
                // Recorded when the type was registered.
                continue;
            }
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
            tag: self.tags.get(name).cloned(),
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
            tag: None,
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
        if literal_string(&annotation.type_annotation).is_some() {
            return Err(self.error(
                annotation.type_annotation.span(),
                "only interfaces and object types can have a literal `kind`",
            ));
        }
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

/// The text of a type such as `"circle"`.
fn literal_string(ty: &TSType) -> Option<String> {
    let TSType::TSLiteralType(literal) = ty else {
        return None;
    };
    let js::TSLiteral::StringLiteral(string) = &literal.literal else {
        return None;
    };
    string.value.as_str().map(str::to_string)
}

/// The tag, if this member of an object type is `kind: "..."`.
fn kind_tag(member: &TSSignature) -> Option<String> {
    let TSSignature::TSPropertySignature(property) = member else {
        return None;
    };
    let PropertyKey::StaticIdentifier(key) = &property.key else {
        return None;
    };
    let annotation = property.type_annotation.as_ref()?;
    if key.name.as_str() != "kind" {
        return None;
    }
    literal_string(&annotation.type_annotation)
}

fn without_null(ty: &Type) -> &Type {
    match ty {
        Type::Nullable(inner) => inner,
        other => other,
    }
}
