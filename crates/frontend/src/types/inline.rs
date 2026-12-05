//! Object types written where they are used: `{ x: number }`.
//!
//! Each becomes an interface of a made-up name, `__Obj1`, found by walking the
//! file before anything is lowered (the types in annotations are looked up with
//! `&self`, so they cannot be made on the way). Two that are written the same
//! (apart from spaces and `,` or `;`) are one type. A `type X = { ... }` is not
//! one of these: it already has a name.

use crate::ast::{TypeDecl, TypeKind};
use crate::diagnostic::Diagnostic;
use crate::lower::{Lowered, Lowerer};
use crate::types::kind_tag;
use oxc_ast::ast as js;
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Give each a name, so that unions and aliases can refer to it.
    Name,
    /// Lower its members, once every type has a name.
    Define,
}

/// Walks a file for the literals and does one phase to each.
struct Finder<'l, 's> {
    lowerer: &'l mut Lowerer,
    source: &'s str,
    phase: Phase,
    error: Option<Diagnostic>,
    /// The type parameters of the declarations around the place being visited.
    params: Vec<String>,
}

impl Finder<'_, '_> {
    /// Walks `inside` with the names in `<T, U>` added to those that are known.
    fn with_params<'a>(
        &mut self,
        declared: Option<&js::TSTypeParameterDeclaration<'a>>,
        inside: impl FnOnce(&mut Self),
    ) {
        let before = self.params.len();
        if let Some(declared) = declared {
            self.params
                .extend(declared.params.iter().map(|p| p.name.name.to_string()));
        }
        inside(self);
        self.params.truncate(before);
    }
}

/// Which of `known` a type literal names, in the order of `known`.
struct Mentions<'k> {
    known: &'k [String],
    found: Vec<String>,
}

impl<'a> Visit<'a> for Mentions<'_> {
    fn visit_ts_type_reference(&mut self, it: &js::TSTypeReference<'a>) {
        if let js::TSTypeName::IdentifierReference(id) = &it.type_name
            && it.type_arguments.is_none()
            && self.known.iter().any(|name| name == id.name.as_str())
            && !self.found.iter().any(|name| name == id.name.as_str())
        {
            self.found.push(id.name.to_string());
        }
        walk::walk_ts_type_reference(self, it);
    }
}

impl<'a> Visit<'a> for Finder<'_, '_> {
    fn visit_ts_type_literal(&mut self, it: &js::TSTypeLiteral<'a>) {
        walk::walk_ts_type_literal(self, it);
        if self.error.is_some() {
            return;
        }
        let result = match self.phase {
            Phase::Name => {
                let around = self.params.clone();
                self.lowerer.name_inline(it, self.source, &around)
            }
            Phase::Define => self.lowerer.define_inline(it),
        };
        if let Err(error) = result {
            self.error = Some(error);
        }
    }

    fn visit_ts_type_reference(&mut self, it: &js::TSTypeReference<'a>) {
        walk::walk_ts_type_reference(self, it);
        if self.error.is_some() || self.phase != Phase::Name {
            return;
        }
        if let Err(error) = self.lowerer.name_derived(it, self.source) {
            self.error = Some(error);
        }
    }

    fn visit_ts_intersection_type(&mut self, it: &js::TSIntersectionType<'a>) {
        walk::walk_ts_intersection_type(self, it);
        if self.error.is_some() || self.phase != Phase::Name {
            return;
        }
        if let Err(error) = self.lowerer.name_intersection(it, self.source) {
            self.error = Some(error);
        }
    }

    // `type X = { ... }` is a declaration already: only what is inside it counts.
    fn visit_ts_type_alias_declaration(&mut self, it: &js::TSTypeAliasDeclaration<'a>) {
        self.with_params(it.type_parameters.as_deref(), |this| {
            match &it.type_annotation {
                js::TSType::TSTypeLiteral(literal) => {
                    for member in &literal.members {
                        this.visit_ts_signature(member);
                    }
                }
                _ => walk::walk_ts_type_alias_declaration(this, it),
            }
        });
    }

    // The type parameters of what encloses a literal are visible inside it.
    fn visit_class(&mut self, it: &js::Class<'a>) {
        self.with_params(it.type_parameters.as_deref(), |this| {
            walk::walk_class(this, it)
        });
    }

    fn visit_function(&mut self, it: &js::Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        self.with_params(it.type_parameters.as_deref(), |this| {
            walk::walk_function(this, it, flags)
        });
    }

    fn visit_arrow_function_expression(&mut self, it: &js::ArrowFunctionExpression<'a>) {
        self.with_params(it.type_parameters.as_deref(), |this| {
            walk::walk_arrow_function_expression(this, it)
        });
    }

    fn visit_ts_interface_declaration(&mut self, it: &js::TSInterfaceDeclaration<'a>) {
        self.with_params(it.type_parameters.as_deref(), |this| {
            walk::walk_ts_interface_declaration(this, it)
        });
    }
}

impl Lowerer {
    pub(crate) fn name_inlines(&mut self, program: &js::Program) -> Lowered<()> {
        self.find_inlines(program, Phase::Name)
    }

    pub(crate) fn define_inlines(&mut self, program: &js::Program) -> Lowered<()> {
        self.find_inlines(program, Phase::Define)
    }

    fn find_inlines(&mut self, program: &js::Program, phase: Phase) -> Lowered<()> {
        let mut finder = Finder {
            lowerer: self,
            source: program.source_text,
            phase,
            error: None,
            params: Vec::new(),
        };
        finder.visit_program(program);
        match finder.error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn name_inline(
        &mut self,
        literal: &js::TSTypeLiteral,
        source: &str,
        around: &[String],
    ) -> Lowered<()> {
        // A literal that names a type parameter of its surroundings (`{ p: number; v: T }`
        // inside `class Queue<T>`) is a generic interface of those parameters.
        let mut mentions = Mentions {
            known: around,
            found: Vec::new(),
        };
        mentions.visit_ts_type_literal(literal);
        let generic: Vec<String> = around
            .iter()
            .filter(|name| mentions.found.contains(name))
            .fold(Vec::new(), |mut kept, name| {
                if !kept.contains(name) {
                    kept.push(name.clone());
                }
                kept
            });
        let text = literal.span.source_text(source);
        // The same type, written with other spaces or separators.
        let key: String = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| if c == ',' { ';' } else { c })
            .collect::<String>()
            .replace(";}", "}");
        let key = if generic.is_empty() {
            key
        } else {
            format!("{key}<{}>", generic.join(","))
        };
        let name = match self.inline_shapes.get(&key) {
            Some(name) => name.clone(),
            None => {
                let name = format!("__Obj{}", self.inline_shapes.len() + 1);
                self.taken.insert(name.clone());
                self.types.insert(name.clone(), TypeKind::Interface);
                if let Some((field, tag, boolean)) = literal.members.iter().find_map(kind_tag) {
                    if boolean {
                        self.tag_booleans.insert(name.clone());
                    }
                    self.tag_fields.insert(name.clone(), field);
                    self.tags.insert(name.clone(), tag);
                }
                let written = text.split_whitespace().collect::<Vec<_>>().join(" ");
                self.renamed
                    .add_member(name.clone(), written, String::new());
                self.record_keys(
                    &name,
                    super::keys::KeyNames::of(super::keys::signature_keys(&literal.members)),
                );
                if !generic.is_empty() {
                    self.generic_types.insert(name.clone(), generic.len());
                    self.inline_generic.insert(name.clone(), generic);
                }
                self.inline_shapes.insert(key, name.clone());
                self.inline_to_define.push(name.clone());
                name
            }
        };
        self.file_mut().inline.insert(literal.span.start, name);
        Ok(())
    }

    fn define_inline(&mut self, literal: &js::TSTypeLiteral) -> Lowered<()> {
        let name = self.file().inline[&literal.span.start].clone();
        // Only the first of those written alike.
        if !self.inline_to_define.contains(&name) {
            return Ok(());
        }
        self.inline_to_define.retain(|waiting| *waiting != name);
        let params = self.inline_generic.get(&name).cloned().unwrap_or_default();
        self.type_params = params.clone();
        let declaration = self.object_type(&name, literal.span(), &literal.members);
        self.type_params.clear();
        let declaration = TypeDecl {
            type_params: params,
            ..declaration?
        };
        self.inline_types.push(declaration);
        Ok(())
    }
}
