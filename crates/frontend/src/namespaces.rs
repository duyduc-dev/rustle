//! `import * as lib from "./lib"` becomes one named import for each `lib.name`.
//!
//! The tree is changed before anything is lowered: `lib.f` is read as a plain
//! name `lib__f`, imported as `import { f as lib__f }`, and `lib.T` in a type
//! is `import type { T as lib__T }`. So a namespace needs nothing of its own
//! later, and it can only be used the way TypeScript code nearly always uses
//! one: followed by a name.

use oxc_allocator::Allocator;
use oxc_ast::ast as js;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::{VisitMut, walk_mut};
use oxc_span::Span;
use std::collections::{HashMap, HashSet};

/// An error found while rewriting: where, and what.
pub(crate) struct Mistake {
    pub(crate) offset: u32,
    pub(crate) message: String,
}

/// What a file takes from a namespace.
#[derive(Default)]
struct Taken {
    /// The names used, with where each is first written, and whether it is
    /// used as a value (or only as a type).
    names: Vec<(String, Span, bool)>,
}

struct Rewriter<'a> {
    ast: AstBuilder<'a>,
    allocator: &'a Allocator,
    spaces: HashMap<String, Taken>,
    /// Every name the file declares or writes by itself.
    declared: HashSet<String>,
    mistake: Option<Mistake>,
}

impl<'a> Rewriter<'a> {
    fn fail(&mut self, span: Span, message: String) {
        if self.mistake.is_none() {
            self.mistake = Some(Mistake {
                offset: span.start,
                message,
            });
        }
    }

    /// The name that stands for `space.name` in the file.
    fn local(&self, space: &str, name: &str) -> &'a str {
        self.allocator.alloc_str(&format!("{space}__{name}"))
    }

    /// Notes that `space.name` is used, and gives the name that replaces it.
    fn take(&mut self, space: &str, name: &str, span: Span, value: bool) -> &'a str {
        let taken = self.spaces.get_mut(space).expect("a namespace");
        match taken.names.iter_mut().find(|(known, ..)| known == name) {
            Some(known) => known.2 |= value,
            None => taken.names.push((name.to_string(), span, value)),
        }
        self.local(space, name)
    }

    /// The namespace that `expression` is a plain name of.
    fn space_of(&self, expression: &js::Expression<'a>) -> Option<String> {
        match expression {
            js::Expression::Identifier(id) if self.spaces.contains_key(id.name.as_str()) => {
                Some(id.name.to_string())
            }
            _ => None,
        }
    }
}

impl<'a> VisitMut<'a> for Rewriter<'a> {
    // The specifiers are made again afterwards.
    fn visit_import_declaration(&mut self, _: &mut js::ImportDeclaration<'a>) {}

    fn visit_binding_identifier(&mut self, it: &mut js::BindingIdentifier<'a>) {
        let name = it.name.as_str();
        if self.spaces.contains_key(name) {
            let message = format!("`{name}` is already the name of a namespace import");
            self.fail(it.span, message);
        }
        self.declared.insert(name.to_string());
    }

    fn visit_identifier_reference(&mut self, it: &mut js::IdentifierReference<'a>) {
        let name = it.name.as_str();
        if self.spaces.contains_key(name) {
            let message = format!("`{name}` can only be used as `{name}.name`");
            self.fail(it.span, message);
        }
        self.declared.insert(name.to_string());
    }

    fn visit_expression(&mut self, it: &mut js::Expression<'a>) {
        if let js::Expression::StaticMemberExpression(member) = it
            && !member.optional
            && let Some(space) = self.space_of(&member.object)
        {
            let property = &member.property;
            let local = self.take(&space, property.name.as_str(), property.span, true);
            let id = js::IdentifierReference::new(member.span, local, &self.ast);
            *it = js::Expression::Identifier(oxc_allocator::Box::new_in(id, &self.ast));
            return;
        }
        walk_mut::walk_expression(self, it);
    }

    fn visit_ts_type_name(&mut self, it: &mut js::TSTypeName<'a>) {
        if let js::TSTypeName::QualifiedName(qualified) = it
            && let js::TSTypeName::IdentifierReference(left) = &qualified.left
            && self.spaces.contains_key(left.name.as_str())
        {
            let space = left.name.to_string();
            let right = &qualified.right;
            let local = self.take(&space, right.name.as_str(), right.span, false);
            *it = js::TSTypeName::new_identifier_reference(qualified.span, local, &self.ast);
            return;
        }
        walk_mut::walk_ts_type_name(self, it);
    }
}

/// Replaces each `import * as` of the file, or says what is wrong with it.
pub(crate) fn rewrite<'a>(
    allocator: &'a Allocator,
    program: &mut js::Program<'a>,
) -> Result<(), Mistake> {
    let mut spaces = HashMap::new();
    for statement in &program.body {
        if let js::Statement::ImportDeclaration(node) = statement {
            for specifier in node.specifiers.iter().flatten() {
                if let js::ImportDeclarationSpecifier::ImportNamespaceSpecifier(space) = specifier {
                    spaces.insert(space.local.name.to_string(), Taken::default());
                }
            }
        }
    }
    if spaces.is_empty() {
        return Ok(());
    }
    let ast = AstBuilder::new(allocator);
    let mut rewriter = Rewriter {
        ast: AstBuilder::new(allocator),
        allocator,
        spaces,
        declared: HashSet::new(),
        mistake: None,
    };
    rewriter.visit_program(program);
    // Specifiers of the other imports are declared names too.
    for statement in &program.body {
        if let js::Statement::ImportDeclaration(node) = statement {
            for specifier in node.specifiers.iter().flatten() {
                if let js::ImportDeclarationSpecifier::ImportSpecifier(named) = specifier {
                    rewriter.declared.insert(named.local.name.to_string());
                }
            }
        }
    }
    let spaces = std::mem::take(&mut rewriter.spaces);
    for (space, taken) in &spaces {
        for (name, span, _) in &taken.names {
            let local = rewriter.local(space, name);
            if rewriter.declared.contains(local) {
                let message = format!(
                    "`{local}` is also written in this file, so `{space}.{name}` cannot be read as it"
                );
                rewriter.fail(*span, message);
            }
        }
    }
    if let Some(mistake) = rewriter.mistake {
        return Err(mistake);
    }
    for statement in &mut program.body {
        let js::Statement::ImportDeclaration(node) = statement else {
            continue;
        };
        let Some(specifiers) = &mut node.specifiers else {
            continue;
        };
        let mut made = Vec::new();
        specifiers.retain(|specifier| match specifier {
            js::ImportDeclarationSpecifier::ImportNamespaceSpecifier(space) => {
                let taken = &spaces[space.local.name.as_str()];
                for (name, span, value) in &taken.names {
                    let kind = if *value {
                        js::ImportOrExportKind::Value
                    } else {
                        js::ImportOrExportKind::Type
                    };
                    let local = rewriter.local(space.local.name.as_str(), name);
                    let name: &str = allocator.alloc_str(name);
                    made.push(js::ImportDeclarationSpecifier::new_import_specifier(
                        *span,
                        js::ModuleExportName::new_identifier_name(*span, name, &ast),
                        js::BindingIdentifier::new(*span, local, &ast),
                        kind,
                        &ast,
                    ));
                }
                false
            }
            _ => true,
        });
        specifiers.extend(made);
    }
    Ok(())
}
