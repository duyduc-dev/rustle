//! What `export` is written before.

use crate::lower::{DeclaredConst, Initial, Lowered, Lowerer, TopLevel, Written, const_functions};
use crate::statements::bound_names;
use crate::types::TypeSource;
use oxc_ast::ast as js;
use oxc_span::GetSpan;

impl Lowerer {
    /// Records what `export` is written before.
    pub(crate) fn exported<'a, 'b>(
        &mut self,
        declaration: &'b js::Declaration<'a>,
        found: &mut TopLevel<'a, 'b>,
    ) -> Lowered<()> {
        let entry = self.in_entry();
        match declaration {
            js::Declaration::FunctionDeclaration(function) => {
                self.declare_function(function, true, found)?;
            }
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
            // An enum is a value in JavaScript, so another file may import it
            // by name; the file being built still cannot export one.
            js::Declaration::TSEnumDeclaration(node) if !entry => {
                self.declare_enum(node)?;
                let name = node.id.name.to_string();
                let file = self.file_mut();
                file.exported_values.insert(name.clone());
                file.exported_types.insert(name);
            }
            js::Declaration::TSEnumDeclaration(node) => {
                return Err(self
                    .error(node.span, "an enum cannot be exported to JavaScript yet")
                    .with_help("remove `export`, and export functions that use the enum"));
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
                found.class(node);
            }
            js::Declaration::VariableDeclaration(node) => {
                if let Some(functions) = const_functions(node) {
                    for (id, arrow) in functions {
                        let written = Written::Const(arrow, id.span);
                        let name = self.declare_named(id, written, true, found)?;
                        let declared = DeclaredConst {
                            file: self.current,
                            end: node.span.end,
                            written: id.name.to_string(),
                        };
                        self.const_functions.insert(name, declared);
                    }
                } else if entry {
                    return Err(self
                        .error(
                            node.span,
                            "only functions can be exported to JavaScript for now",
                        )
                        .with_help(
                            "a function is `export const name = (x: number): number => ...`, \
                             with the types on the arrow function",
                        ));
                } else {
                    for declarator in &node.declarations {
                        for id in bound_names(&declarator.id) {
                            let name = id.name.to_string();
                            self.file_mut().exported_values.insert(name);
                        }
                    }
                    found.globals.push(Initial::Variables(node));
                }
            }
            other => {
                let message = if entry {
                    "only functions can be exported to JavaScript for now"
                } else {
                    "only functions, variables, classes and types can be exported"
                };
                return Err(self.error(other.span(), message));
            }
        }
        Ok(())
    }
}
