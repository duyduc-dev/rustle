//! What a file declares: its functions and types, found before any of them is
//! lowered, so that code can use one declared later.

use crate::lower::{Lowered, Lowerer, RESERVED_EXPORTS};
use crate::statements::bound_names;
use crate::types::TypeSource;
use oxc_ast::ast::{self as js, Statement};
use oxc_span::GetSpan;

/// A function at the top level.
pub(crate) struct Declared<'a, 'b> {
    pub(crate) function: &'b js::Function<'a>,
    pub(crate) name: String,
    /// JavaScript can call it.
    pub(crate) exported: bool,
}

/// The top level of a file.
// `<'a, 'b>` are lifetimes: this only borrows nodes from the parsed tree.
pub(crate) struct TopLevel<'a, 'b> {
    pub(crate) functions: Vec<Declared<'a, 'b>>,
    pub(crate) types: Vec<TypeSource<'a, 'b>>,
    pub(crate) globals: Vec<&'b js::VariableDeclaration<'a>>,
}

impl Lowerer {
    pub(crate) fn top_level<'a, 'b>(
        &mut self,
        statements: &'b [Statement<'a>],
    ) -> Lowered<TopLevel<'a, 'b>> {
        let mut found = TopLevel {
            functions: Vec::new(),
            types: Vec::new(),
            globals: Vec::new(),
        };
        for statement in statements {
            let (function, exported) = match statement {
                Statement::FunctionDeclaration(function) => (&**function, false),
                // Followed once every file's names are known.
                Statement::ImportDeclaration(_) => continue,
                Statement::VariableDeclaration(node) => {
                    found.globals.push(node);
                    continue;
                }
                Statement::TSInterfaceDeclaration(node) => {
                    found.types.push(TypeSource::Interface(node));
                    continue;
                }
                Statement::TSTypeAliasDeclaration(node) => {
                    found.types.push(TypeSource::Alias(node));
                    continue;
                }
                Statement::ClassDeclaration(node) => {
                    found.types.push(TypeSource::Class(node));
                    continue;
                }
                Statement::ExportDeclaration(export) => {
                    match self.exported(&export.declaration, &mut found)? {
                        Some(function) => (function, true),
                        None => continue,
                    }
                }
                Statement::ExportDefaultDeclaration(node) => {
                    return Err(self
                        .error(node.span, "default exports are not supported")
                        .with_help("export by name: `export function name(...)`"));
                }
                Statement::ExportNamedDeclaration(_)
                | Statement::ExportFromDeclaration(_)
                | Statement::ExportAllDeclaration(_) => {
                    return Err(self
                        .error(
                            statement.span(),
                            "export lists and re-exports are not supported",
                        )
                        .with_help("write `export` before the declaration itself"));
                }
                other => {
                    return Err(self.error(
                        other.span(),
                        "only imports, functions, interfaces, classes and variables are allowed \
                         at the top level",
                    ));
                }
            };
            // Only the file being built has exports that JavaScript calls.
            let to_javascript = exported && self.in_entry();
            let declared = self.declare_function(function, to_javascript)?;
            if exported && let Some(id) = &function.id {
                let name = id.name.to_string();
                self.file_mut().exported_values.insert(name);
            }
            found.functions.push(declared);
        }
        // After the functions, so that a clash is reported at the variable.
        for declaration in &found.globals {
            self.declare_globals(declaration)?;
        }
        Ok(found)
    }

    /// Checks a function's name and records it.
    fn declare_function<'a, 'b>(
        &mut self,
        function: &'b js::Function<'a>,
        exported: bool,
    ) -> Lowered<Declared<'a, 'b>> {
        let Some(id) = &function.id else {
            return Err(self.error(function.span, "functions must have a name"));
        };
        let name = id.name.as_str();
        self.check_name(name, id.span)?;
        // The loader's own names for listeners start with `wasm_bindgen_`.
        let used_by_loader = RESERVED_EXPORTS.contains(&name) || name.starts_with("wasm_bindgen_");
        if exported && used_by_loader {
            return Err(self.error(
                id.span,
                format!("`{name}` is a reserved name and cannot be exported"),
            ));
        }
        let program_name = self.claim(name);
        if !self.function_names.insert(program_name.clone()) {
            return Err(self.error(id.span, format!("function `{name}` is declared twice")));
        }
        let values = &mut self.file_mut().values;
        values.insert(name.to_string(), program_name.clone());
        Ok(Declared {
            function,
            name: program_name,
            exported,
        })
    }
}

impl Lowerer {
    /// Records what `export` is written before. A function is handed back, to be
    /// declared like any other.
    fn exported<'a, 'b>(
        &mut self,
        declaration: &'b js::Declaration<'a>,
        found: &mut TopLevel<'a, 'b>,
    ) -> Lowered<Option<&'b js::Function<'a>>> {
        let entry = self.in_entry();
        match declaration {
            js::Declaration::FunctionDeclaration(function) => return Ok(Some(function)),
            // Types have no runtime value, so exporting one changes nothing for
            // JavaScript.
            js::Declaration::TSInterfaceDeclaration(node) => {
                let name = node.id.name.to_string();
                self.file_mut().exported_types.insert(name);
                found.types.push(TypeSource::Interface(node));
            }
            js::Declaration::TSTypeAliasDeclaration(node) => {
                let name = node.id.name.to_string();
                self.file_mut().exported_types.insert(name);
                found.types.push(TypeSource::Alias(node));
            }
            js::Declaration::ClassDeclaration(node) if entry => {
                return Err(self
                    .error(node.span, "classes cannot be exported to JavaScript yet")
                    .with_help("remove `export`, and export functions that use the class"));
            }
            js::Declaration::ClassDeclaration(node) => {
                if let Some(id) = &node.id {
                    let file = self.file_mut();
                    file.exported_values.insert(id.name.to_string());
                    file.exported_types.insert(id.name.to_string());
                }
                found.types.push(TypeSource::Class(node));
            }
            js::Declaration::VariableDeclaration(node) if !entry => {
                for declarator in &node.declarations {
                    for id in bound_names(&declarator.id) {
                        let name = id.name.to_string();
                        self.file_mut().exported_values.insert(name);
                    }
                }
                found.globals.push(node);
            }
            other => {
                let message = if entry {
                    "only functions can be exported for now"
                } else {
                    "only functions, variables, classes and types can be exported"
                };
                return Err(self.error(other.span(), message));
            }
        }
        Ok(None)
    }
}
