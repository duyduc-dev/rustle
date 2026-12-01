//! What `import` brings into a file.

use crate::lower::{Lowered, Lowerer};
use crate::types::BUILT_IN_TYPES;
use oxc_ast::ast::{self as js, ImportDeclarationSpecifier, ModuleExportName, Statement};

const NAMED: &str = "import by name: `import { name } from \"./file.ts\"`";

impl Lowerer {
    /// Takes in what each `import` of a file names. `targets` says which file
    /// each declaration is about, in the order written.
    pub(crate) fn imports(&mut self, program: &js::Program, targets: &[usize]) -> Lowered<()> {
        let declarations = program.body.iter().filter_map(|statement| match statement {
            Statement::ImportDeclaration(node) => Some(node),
            _ => None,
        });
        for (node, &target) in declarations.zip(targets) {
            if node.with_clause.is_some() || node.phase.is_some() {
                return Err(self.error(node.span, "this form of `import` is not supported"));
            }
            let Some(specifiers) = &node.specifiers else {
                return Err(self
                    .error(node.span, "an import must say what it takes")
                    .with_help(NAMED));
            };
            for specifier in specifiers {
                match specifier {
                    ImportDeclarationSpecifier::ImportSpecifier(specifier) => {
                        let from = node.source.value.as_str().unwrap_or_default();
                        let from = format!("\"{from}\"");
                        let type_only =
                            node.import_kind.is_type() || specifier.import_kind.is_type();
                        self.import_name(specifier, &from, target, type_only)?;
                    }
                    ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => {
                        return Err(self
                            .error(specifier.span, "default imports are not supported")
                            .with_help(NAMED));
                    }
                    ImportDeclarationSpecifier::ImportNamespaceSpecifier(specifier) => {
                        return Err(self
                            .error(specifier.span, "`import * as` is not supported")
                            .with_help(NAMED));
                    }
                }
            }
        }
        Ok(())
    }

    /// One name between the braces. `from` is the other file as written.
    fn import_name(
        &mut self,
        specifier: &js::ImportSpecifier,
        from: &str,
        target: usize,
        type_only: bool,
    ) -> Lowered<()> {
        let ModuleExportName::IdentifierName(id) = &specifier.imported else {
            return Err(self.error(specifier.span, "write the name without quotes"));
        };
        let (imported, local) = (id.name.as_str(), specifier.local.name.as_str());
        let Some(name) = self.files[target].own.get(imported).cloned() else {
            return Err(self.error(id.span, format!("{from} declares no `{imported}`")));
        };
        let is_value = self.files[target].exported_values.contains(imported);
        let is_type = self.files[target].exported_types.contains(imported);
        if !is_value && !is_type {
            return Err(self
                .error(id.span, format!("`{imported}` is not exported by {from}"))
                .with_help("write `export` before its declaration"));
        }
        self.check_name(local, specifier.local.span)?;
        let file = self.file();
        if file.values.contains_key(local) || file.types.contains_key(local) {
            let message = format!("`{local}` is declared twice");
            return Err(self.error(specifier.local.span, message));
        }
        if type_only && !is_type {
            return Err(self
                .error(id.span, format!("`{imported}` is not a type"))
                .with_help("import it without `type`"));
        }
        // As Node requires: it removes types without looking at the other file,
        // so it would look for a value of this name there.
        if !type_only && !is_value {
            let help = format!("write `import type {{ {imported} }} from {from}`");
            return Err(self
                .error(
                    id.span,
                    format!("`{imported}` is a type: import it with `import type`"),
                )
                .with_help(help));
        }
        if is_type && BUILT_IN_TYPES.contains(&local) {
            let message = format!("`{local}` is a reserved type name");
            return Err(self.error(specifier.local.span, message));
        }
        // A local variable could have this name, and hide the function in the
        // generated Rust. None can have a made-up one.
        if local != imported && name == imported && self.function_names.contains(imported) {
            self.aliased.insert(name.clone());
        }
        let file = self.file_mut();
        if !type_only {
            file.values.insert(local.to_string(), name.clone());
        } else if is_value {
            file.type_only.insert(local.to_string());
        }
        if is_type {
            file.types.insert(local.to_string(), name);
        }
        Ok(())
    }
}
