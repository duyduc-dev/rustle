//! What a file declares: its functions and types, found before any of them is
//! lowered, so that code can use one declared later.

use crate::lower::{Lowered, Lowerer, RESERVED_EXPORTS};
use crate::types::TypeSource;
use oxc_ast::ast::{self as js, Statement};
use oxc_span::GetSpan;

/// A function at the top level.
pub(crate) struct Declared<'a, 'b> {
    pub(crate) function: &'b js::Function<'a>,
    pub(crate) name: String,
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
                Statement::FunctionDeclaration(function) => (function, false),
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
                Statement::ExportDeclaration(export) => match &export.declaration {
                    js::Declaration::FunctionDeclaration(function) => (function, true),
                    // Types have no runtime value, so exporting one changes
                    // nothing.
                    js::Declaration::TSInterfaceDeclaration(node) => {
                        found.types.push(TypeSource::Interface(node));
                        continue;
                    }
                    js::Declaration::TSTypeAliasDeclaration(node) => {
                        found.types.push(TypeSource::Alias(node));
                        continue;
                    }
                    js::Declaration::ClassDeclaration(node) => {
                        return Err(self
                            .error(node.span, "classes cannot be exported to JavaScript yet")
                            .with_help(
                                "remove `export`, and export functions that use the class",
                            ));
                    }
                    other => {
                        return Err(
                            self.error(other.span(), "only functions can be exported for now")
                        );
                    }
                },
                other => {
                    return Err(self.error(
                        other.span(),
                        "only functions, interfaces, classes and variables are allowed at the top \
                         level",
                    ));
                }
            };
            found
                .functions
                .push(self.declare_function(function, exported)?);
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
        if !self.function_names.insert(name.to_string()) {
            return Err(self.error(id.span, format!("function `{name}` is declared twice")));
        }
        Ok(Declared {
            function,
            name: name.to_string(),
            exported,
        })
    }
}
