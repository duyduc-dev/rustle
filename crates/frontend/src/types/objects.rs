//! Interfaces and object types.

use crate::ast::Field;
use crate::ast::Nothing;
use crate::ast::Type;
use crate::ast::TypeDecl;
use crate::ast::TypeKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::types::TypeSource;
use crate::types::is_signature_alias;
use crate::types::without_null;
use oxc_ast::ast::{self as js, PropertyKey, TSSignature, TSType};
use oxc_span::{GetSpan, Span};
use std::collections::HashSet;

/// The text of a type such as `"circle"`.
pub(crate) fn literal_string(ty: &TSType) -> Option<String> {
    let TSType::TSLiteralType(literal) = ty else {
        return None;
    };
    let js::TSLiteral::StringLiteral(string) = &literal.literal else {
        return None;
    };
    string.value.as_str().map(str::to_string)
}

/// The names that may hold the tag of an object type, as `kind` does.
pub(crate) const TAG_NAMES: [&str; 5] = ["kind", "type", "tag", "status", "variant"];

/// More names, for a tag that is `true` or `false`.
const FLAG_NAMES: [&str; 3] = ["ok", "success", "done"];

/// The tag a type such as `"circle"`, `true` or `false` gives, and whether it is a
/// boolean.
pub(crate) fn literal_tag(ty: &TSType) -> Option<(String, bool)> {
    if let TSType::TSLiteralType(literal) = ty
        && let js::TSLiteral::BooleanLiteral(flag) = &literal.literal
    {
        return Some((flag.value.to_string(), true));
    }
    literal_string(ty).map(|text| (text, false))
}

/// The property, the tag and whether it is a boolean, if this member of an object
/// type is `kind: "..."` or the same with another of `TAG_NAMES`, or `ok: true`.
pub(crate) fn kind_tag(member: &TSSignature) -> Option<(String, String, bool)> {
    let TSSignature::TSPropertySignature(property) = member else {
        return None;
    };
    let PropertyKey::StaticIdentifier(key) = &property.key else {
        return None;
    };
    let annotation = property.type_annotation.as_ref()?;
    if property.optional {
        return None;
    }
    let (tag, boolean) = literal_tag(&annotation.type_annotation)?;
    let name = key.name.as_str();
    let allowed = TAG_NAMES.contains(&name) || (boolean && FLAG_NAMES.contains(&name));
    allowed.then(|| (name.to_string(), tag, boolean))
}

impl Lowerer {
    /// `None` for a `type` that only names another type.
    pub(crate) fn type_declaration(&mut self, source: &TypeSource) -> Lowered<Option<TypeDecl>> {
        let declaration = match source {
            TypeSource::Interface(node) if is_signature_alias(node) => {
                return Ok(None);
            }
            TypeSource::Interface(node) => {
                if node.declare {
                    return Err(self.error(node.span, "`declare` is not supported"));
                }
                let name = self.own_name(node.id.name.as_str());
                let parameters = node.type_parameters.as_deref();
                self.with_type_parameters(parameters, |this| {
                    // After the type parameters, which the parents may use.
                    let parents = this.extended(node, &name)?;
                    let declaration = this.object_type(&name, node.id.span, &node.body.body)?;
                    Ok(TypeDecl {
                        parents,
                        ..declaration
                    })
                })
            }
            TypeSource::Alias(node) => {
                let TSType::TSTypeLiteral(literal) = &node.type_annotation else {
                    return Ok(None);
                };
                let name = self.own_name(node.id.name.as_str());
                let parameters = node.type_parameters.as_deref();
                self.with_type_parameters(parameters, |this| {
                    this.object_type(&name, node.id.span, &literal.members)
                })
            }
            TypeSource::Class(node) => {
                let parameters = node.type_parameters.as_deref();
                self.with_type_parameters(parameters, |this| this.class(node))
            }
        };
        declaration.map(Some)
    }

    /// The interfaces after `extends`, by their names in the program.
    fn extended(&mut self, node: &js::TSInterfaceDeclaration, child: &str) -> Lowered<Vec<String>> {
        if node.extends.is_empty() {
            return Ok(Vec::new());
        }
        let mut names: Vec<String> = Vec::new();
        for parent in &node.extends {
            let js::TSTypeName::IdentifierReference(id) = &parent.type_name else {
                return Err(self.error(parent.span, "unsupported type"));
            };
            let written = id.name.as_str();
            let Some(name) = self.type_named(written) else {
                return Err(self.error(id.span, format!("cannot find type `{written}`")));
            };
            let name = name.to_string();
            if let Some(arguments) = &parent.type_arguments {
                let mut written = Vec::new();
                for argument in &arguments.params {
                    written.push(self.held_type(argument)?);
                }
                self.parent_args
                    .insert((child.to_string(), name.clone()), written);
            }
            let name = name.as_str();
            if self.types.get(name) != Some(&TypeKind::Interface) {
                let message =
                    format!("`{written}` is a class: an interface can only extend an interface");
                return Err(self.error(id.span, message));
            }
            if names.iter().any(|seen| seen == name) {
                return Err(self.error(id.span, format!("`{written}` is extended twice")));
            }
            names.push(name.to_string());
        }
        Ok(names)
    }

    /// Lowers a declaration that may have `<T, U>`: the names mean types
    /// to be filled in while it is lowered, and it keeps them.
    fn with_type_parameters(
        &mut self,
        parameters: Option<&js::TSTypeParameterDeclaration>,
        lower: impl FnOnce(&mut Self) -> Lowered<TypeDecl>,
    ) -> Lowered<TypeDecl> {
        let (names, bounds) = match parameters {
            Some(parameters) => self.parameter_bounds(parameters, true, true)?,
            None => (Vec::new(), Vec::new()),
        };
        self.type_params = names.clone();
        let declaration = lower(self);
        self.type_params.clear();
        declaration.map(|declaration| TypeDecl {
            type_params: names,
            bounds,
            ..declaration
        })
    }

    pub(crate) fn object_type(
        &mut self,
        name: &str,
        span: Span,
        members: &[TSSignature],
    ) -> Lowered<TypeDecl> {
        let mut fields = Vec::new();
        let mut names = HashSet::new();
        for member in members {
            // `run(): void` is a property that holds a function.
            if let TSSignature::TSMethodSignature(method) = member {
                fields.push(self.method_signature(method, &mut names)?);
                continue;
            }
            if let TSSignature::TSIndexSignature(index) = member {
                let message = "an interface with an index signature can have nothing else yet";
                let help = "write `Record<string, V>`, and put the properties in another interface";
                return Err(self.error(index.span, message).with_help(help));
            }
            if let TSSignature::TSCallSignatureDeclaration(call) = member {
                let message = "an interface with a call signature can have nothing else yet";
                let help = "write the function type, `type F = (a: A) => R`, and put the \
                            properties in another interface";
                return Err(self.error(call.span, message).with_help(help));
            }
            let TSSignature::TSPropertySignature(property) = member else {
                return Err(self.error(
                    member.span(),
                    "interfaces can only declare properties and methods so far",
                ));
            };
            let field_name = self.member_name(&property.key, &mut names)?;
            let Some(annotation) = &property.type_annotation else {
                return Err(self.error(
                    property.span,
                    format!("property `{field_name}` needs a type annotation"),
                ));
            };
            if self
                .tag_fields
                .get(name)
                .is_some_and(|tag_field| *tag_field == field_name)
                && literal_tag(&annotation.type_annotation).is_some()
            {
                // Recorded when the type was registered.
                continue;
            }
            let ty = if property.optional {
                self.optional_type(&annotation.type_annotation)?
            } else {
                let ty = self.value_type(&annotation.type_annotation)?;
                if ty.is_undefinable() {
                    // It could be there or not, which only `?` says.
                    let message =
                        format!("write `{field_name}?: T` for a property that may be `undefined`");
                    return Err(self.error(annotation.type_annotation.span(), message));
                }
                ty
            };
            if field_name == "kind" && matches!(without_null(&ty), Type::Text(_)) {
                return Err(self
                    .error(
                        annotation.type_annotation.span(),
                        "the `kind` of an object type is one literal, written in place",
                    )
                    .with_help("write `kind: \"circle\";`, and one object type for each kind"));
            }
            fields.push(Field {
                ty,
                name: field_name,
                pos: self.position(property.span),
                readonly: property.readonly,
                private: false,
                initializer: None,
            });
        }
        Ok(TypeDecl {
            type_params: Vec::new(),
            bounds: Vec::new(),
            parents: Vec::new(),
            implements: Vec::new(),
            implements_applied: Vec::new(),
            implementors: Vec::new(),
            error: None,
            name: name.to_string(),
            kind: TypeKind::Interface,
            tag: self.tags.get(name).cloned(),
            tag_field: self
                .tag_fields
                .get(name)
                .cloned()
                .unwrap_or_else(|| "kind".to_string()),
            tag_boolean: self.tag_booleans.contains(name),
            pos: self.position(span),
            fields,
            constructor: None,
            methods: Vec::new(),
        })
    }

    /// The name of a property, field or method. Each may be used only once.
    /// `name(a: A): R`, or `name?(a: A): R`.
    fn method_signature(
        &mut self,
        method: &js::TSMethodSignature,
        names: &mut HashSet<String>,
    ) -> Lowered<Field> {
        if method.kind != js::TSMethodSignatureKind::Method {
            let message = "getters and setters in interfaces are not supported";
            return Err(self.error(method.span, message));
        }
        if method.type_parameters.is_some() || method.this_param.is_some() {
            return Err(self.error(method.span, "generic and `this` types are not supported"));
        }
        let name = self.member_name(&method.key, names)?;
        let Some(returns) = &method.return_type else {
            let message = format!("method `{name}` needs a return type annotation");
            return Err(self.error(method.span, message));
        };
        let mut ty = self.signature_type(&method.params, &returns.type_annotation)?;
        if method.optional {
            ty = Type::Nullable(Box::new(ty), Nothing::Undefined);
        }
        Ok(Field {
            ty,
            name,
            pos: self.position(method.span),
            readonly: false,
            private: false,
            initializer: None,
        })
    }

    pub(crate) fn member_name(
        &self,
        key: &PropertyKey,
        taken: &mut HashSet<String>,
    ) -> Lowered<String> {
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
}
