//! `keyof T`: the names of the properties of an interface, class or object type.
//!
//! The names are written down when the type is registered, from the syntax tree,
//! because `keyof` can be met in an annotation before any member is lowered.

use crate::ast::Type;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{
    self as js, ClassElement, Expression, PropertyKey, TSAccessibility, TSSignature,
};

/// The names a type declares itself, and the types it takes more from.
#[derive(Default, Clone)]
pub(crate) struct KeyNames {
    own: Vec<String>,
    /// As written after `extends`.
    parents: Vec<String>,
}

impl KeyNames {
    pub(crate) fn of(own: Vec<String>) -> KeyNames {
        KeyNames {
            own,
            parents: Vec::new(),
        }
    }
}

fn key_text(key: &PropertyKey) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::StringLiteral(text) => text.value.as_str().map(str::to_string),
        _ => None,
    }
}

fn visible(accessibility: Option<TSAccessibility>) -> bool {
    !matches!(
        accessibility,
        Some(TSAccessibility::Private | TSAccessibility::Protected)
    )
}

/// The names of an interface or object type.
pub(crate) fn signature_keys(members: &[TSSignature]) -> Vec<String> {
    members
        .iter()
        .filter_map(|member| match member {
            TSSignature::TSPropertySignature(property) => key_text(&property.key),
            TSSignature::TSMethodSignature(method) => key_text(&method.key),
            _ => None,
        })
        .collect()
}

/// The names of an interface that `extends` others.
pub(crate) fn interface_keys(node: &js::TSInterfaceDeclaration) -> KeyNames {
    let parents = node
        .extends
        .iter()
        .filter_map(|parent| match &parent.type_name {
            js::TSTypeName::IdentifierReference(id) => Some(id.name.to_string()),
            _ => None,
        })
        .collect();
    KeyNames {
        own: signature_keys(&node.body.body),
        parents,
    }
}

/// The names of a class that others can see.
pub(crate) fn class_keys(class: &js::Class) -> KeyNames {
    let mut own = Vec::new();
    for element in &class.body.body {
        match element {
            ClassElement::PropertyDefinition(property)
                if !property.r#static && visible(property.accessibility) =>
            {
                own.extend(key_text(&property.key));
            }
            ClassElement::MethodDefinition(method)
                if !method.r#static && visible(method.accessibility) =>
            {
                if method.kind == js::MethodDefinitionKind::Constructor {
                    // `constructor(public x: T)` declares a property too.
                    for param in &method.value.params.items {
                        if (param.accessibility.is_some() || param.readonly)
                            && visible(param.accessibility)
                            && let js::BindingPattern::BindingIdentifier(id) = &param.pattern
                        {
                            own.push(id.name.to_string());
                        }
                    }
                } else {
                    own.extend(key_text(&method.key));
                }
            }
            _ => {}
        }
    }
    let parents = match class.heritage.as_ref().map(|heritage| &heritage.expression) {
        Some(Expression::Identifier(id)) => vec![id.name.to_string()],
        _ => Vec::new(),
    };
    KeyNames { own, parents }
}

impl Lowerer {
    pub(crate) fn record_keys(&mut self, program_name: &str, keys: KeyNames) {
        self.key_names.insert(program_name.to_string(), keys);
    }

    /// `keyof T`: the names as a union of texts.
    pub(crate) fn keyof_type(&self, operand: &js::TSType, span: oxc_span::Span) -> Lowered<Type> {
        let plain = match operand {
            js::TSType::TSNumberKeyword(_) => Some("number"),
            js::TSType::TSStringKeyword(_) => Some("string"),
            js::TSType::TSBooleanKeyword(_) => Some("boolean"),
            _ => None,
        };
        if let Some(word) = plain {
            return Err(self.none_of_them(span, word));
        }
        // `keyof { a: number }`: the literal was named when the file was walked.
        if let js::TSType::TSTypeLiteral(literal) = operand
            && let Some(made) = self.file().inline.get(&literal.span.start)
        {
            return self.keys_as_type(made, "this type", span);
        }
        let js::TSType::TSTypeReference(reference) = operand else {
            let message = "`keyof` needs the name of an interface, a class or an object type";
            return Err(self.error(span, message));
        };
        let js::TSTypeName::IdentifierReference(id) = &reference.type_name else {
            return Err(self.error(span, "`keyof` needs the name of a type"));
        };
        let written = id.name.as_str();
        if let Some(made) = self.file().inline.get(&reference.span.start) {
            let shown = self.renamed.written(made).to_string();
            let message = format!(
                "`keyof` of `{shown}` is not supported yet: write `keyof` of the type it is made from"
            );
            return Err(self.error(span, message));
        }
        if written == "i32" || (self.type_named(written).is_none() && is_builtin_name(written)) {
            return Err(self.none_of_them(span, written));
        }
        let Some(name) = self.type_named(written) else {
            return Err(self.error(id.span, format!("cannot find type `{written}`")));
        };
        self.keys_as_type(name, written, span)
    }

    /// The names of the type called `name` in the program, as a union of texts.
    fn keys_as_type(&self, name: &str, written: &str, span: oxc_span::Span) -> Lowered<Type> {
        let mut names = Vec::new();
        self.collect_keys(name, &mut names, &mut Vec::new());
        names.sort();
        names.dedup();
        if names.is_empty() {
            let message = format!("`keyof {written}` is nothing: `{written}` has no properties");
            return Err(self.error(span, message));
        }
        Ok(Type::Text(names))
    }

    fn none_of_them(&self, span: oxc_span::Span, written: &str) -> crate::diagnostic::Diagnostic {
        let message = format!(
            "`keyof` needs an interface, a class or an object type: `{written}` is none of them"
        );
        self.error(span, message)
    }

    fn collect_keys(&self, name: &str, names: &mut Vec<String>, seen: &mut Vec<String>) {
        if seen.iter().any(|done| done == name) {
            return;
        }
        seen.push(name.to_string());
        let Some(keys) = self.key_names.get(name) else {
            return;
        };
        names.extend(keys.own.iter().cloned());
        for parent in &keys.parents {
            if let Some(program_name) = self.type_named(parent) {
                self.collect_keys(program_name, names, seen);
            }
        }
    }
}

fn is_builtin_name(name: &str) -> bool {
    matches!(
        name,
        "Date" | "RegExp" | "Map" | "Set" | "Array" | "Record" | "Error"
    )
}
