//! `export { a, b as c }`: the same as writing `export` before each declaration.

use crate::lower::{Lowered, Lowerer};
use crate::statements::bound_names;
use oxc_ast::ast::{self as js, ModuleExportName, Statement};
use oxc_span::{GetSpan, Span};
use std::collections::HashMap;

/// What the export lists of a file name: the name in the file, the name it is
/// exported as, and where it is written.
#[derive(Default)]
pub(crate) struct Listed {
    pub(crate) names: HashMap<String, (String, Span)>,
}

/// The names that a declaration brings into the file.
fn declared_names(declaration: &js::Declaration) -> Vec<String> {
    match declaration {
        js::Declaration::FunctionDeclaration(node) => {
            node.id.iter().map(|id| id.name.to_string()).collect()
        }
        js::Declaration::ClassDeclaration(node) => {
            node.id.iter().map(|id| id.name.to_string()).collect()
        }
        js::Declaration::TSInterfaceDeclaration(node) => vec![node.id.name.to_string()],
        js::Declaration::TSTypeAliasDeclaration(node) => vec![node.id.name.to_string()],
        js::Declaration::TSEnumDeclaration(node) => vec![node.id.name.to_string()],
        js::Declaration::VariableDeclaration(node) => node
            .declarations
            .iter()
            .flat_map(|declarator| bound_names(&declarator.id))
            .map(|id| id.name.to_string())
            .collect(),
        _ => Vec::new(),
    }
}

impl Lowerer {
    /// Reads the export lists of a file.
    pub(crate) fn export_lists(&mut self, statements: &[Statement]) -> Lowered<Listed> {
        let mut listed = Listed::default();
        for statement in statements {
            let Statement::ExportNamedDeclaration(list) = statement else {
                continue;
            };
            for specifier in &list.specifiers {
                let (ModuleExportName::IdentifierReference(local), exported) =
                    (&specifier.local, &specifier.exported)
                else {
                    return Err(self.error(specifier.span, "write the names without quotes"));
                };
                let exported = exported.name().to_string();
                if exported == "default" {
                    let message = "`export { ... as default }` is not supported";
                    return Err(self.error(specifier.span, message));
                }
                let local = local.name.to_string();
                if listed
                    .names
                    .insert(local.clone(), (exported, specifier.span))
                    .is_some()
                {
                    return Err(self.error(specifier.span, format!("`{local}` is exported twice")));
                }
            }
        }
        Ok(listed)
    }

    /// The declaration, if the lists export it. All its names go together.
    pub(crate) fn listed_declaration<'s, 'a>(
        &self,
        statement: &'s Statement<'a>,
        listed: &Listed,
    ) -> Lowered<Option<&'s js::Declaration<'a>>> {
        let Some(declaration) = statement.as_declaration() else {
            return Ok(None);
        };
        let names = declared_names(declaration);
        let found: Vec<_> = names
            .iter()
            .filter_map(|name| listed.names.get(name))
            .collect();
        if found.is_empty() {
            return Ok(None);
        }
        if found.len() != names.len() {
            let message = "export every name of this declaration, or write `export` before it";
            return Err(self.error(declaration.span(), message));
        }
        if self.in_entry()
            && listed
                .names
                .iter()
                .any(|(local, (exported, _))| names.contains(local) && exported != local)
        {
            let (_, span) = found[0];
            let message = "an export to JavaScript cannot be renamed yet";
            return Err(self.error(*span, message));
        }
        Ok(Some(declaration))
    }

    /// A name of a declaration with `export` written before it, also in a list.
    pub(crate) fn check_not_listed(
        &self,
        declaration: &js::Declaration,
        listed: &Listed,
    ) -> Lowered<()> {
        for name in declared_names(declaration) {
            if let Some((_, span)) = listed.names.get(&name) {
                return Err(self.error(*span, format!("`{name}` is exported twice")));
            }
        }
        Ok(())
    }

    /// After the declarations: the names that no declaration answers for, and
    /// the names exported under another name.
    pub(crate) fn finish_export_lists(
        &mut self,
        statements: &[Statement],
        listed: &Listed,
    ) -> Lowered<()> {
        let mut declared = Vec::new();
        let mut imported = Vec::new();
        for statement in statements {
            match statement {
                Statement::ImportDeclaration(node) => {
                    for specifier in node.specifiers.iter().flatten() {
                        imported.push(specifier.local().name.to_string());
                    }
                }
                other => {
                    let declaration = match other {
                        Statement::ExportDeclaration(export) => Some(&export.declaration),
                        other => other.as_declaration(),
                    };
                    declared.extend(declaration.map(declared_names).unwrap_or_default());
                }
            }
        }
        let mut order: Vec<_> = listed.names.iter().collect();
        order.sort_by_key(|(_, (_, span))| span.start);
        for (local, (exported, span)) in order {
            if imported.contains(local) {
                let message = format!("`{local}` is imported, and re-exports are not supported");
                return Err(self.error(*span, message));
            }
            if !declared.contains(local) {
                let message = format!("`{local}` is not declared in this file");
                return Err(self.error(*span, message));
            }
            if exported != local {
                self.export_as(local, exported);
            }
        }
        Ok(())
    }

    /// `export { local as exported }` in a file that is not being built: other
    /// files see the declaration by the new name only.
    fn export_as(&mut self, local: &str, exported: &str) {
        let file = self.file_mut();
        if let Some(name) = file.own.get(local).cloned() {
            file.own.insert(exported.to_string(), name);
        }
        if file.exported_values.remove(local) {
            file.exported_values.insert(exported.to_string());
        }
        if file.exported_types.remove(local) {
            file.exported_types.insert(exported.to_string());
        }
    }
}
