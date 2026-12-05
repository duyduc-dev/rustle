//! What `export` is written before.

use crate::ast::{Expr, ExprKind, Function, Stmt, StmtKind, Type};
use crate::lower::{Initial, Lowered, Lowerer, RESERVED_EXPORTS, TopLevel, const_functions};
use crate::statements::bound_names;
use crate::statements::plain_type;
use crate::types::TypeSource;
use oxc_ast::ast as js;
use oxc_span::GetSpan;
use std::collections::HashSet;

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
                    self.declare_consts(node, functions, true, found)?;
                } else if entry {
                    self.exported_value(node)?;
                    found.globals.push(Initial::Variables(node));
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

    /// `export const a = 5;` in the file being built: JavaScript reads `a` as a
    /// name of the module, which the loader fills in when the program has
    /// started. The Wasm side is a function that gives the value, and the CLI
    /// makes the loader call it.
    fn exported_value(&mut self, node: &js::VariableDeclaration) -> Lowered<()> {
        if node.kind != js::VariableDeclarationKind::Const {
            let message = "only `const` values can be exported to JavaScript for now";
            return Err(self
                .error(node.span, message)
                .with_help("a name that changes can be read through an exported function"));
        }
        for declarator in &node.declarations {
            let js::BindingPattern::BindingIdentifier(id) = &declarator.id else {
                let message = "a destructuring cannot be exported to JavaScript for now";
                return Err(self
                    .error(declarator.span, message)
                    .with_help("export each name: `export const a = ...;`"));
            };
            if matches!(
                declarator.init,
                Some(
                    js::Expression::ArrowFunctionExpression(_)
                        | js::Expression::FunctionExpression(_)
                )
            ) {
                let message = "an exported function needs an `export const` of its own";
                return Err(self.error(declarator.span, message).with_help(
                    "write `export const f = (n: number): number => ...;` alone, apart from values",
                ));
            }
            let name = id.name.as_str();
            if RESERVED_EXPORTS.contains(&name) || name.starts_with("wasm_bindgen_") {
                let message = format!("`{name}` is a reserved name and cannot be exported");
                return Err(self.error(id.span, message));
            }
            let ty = match (&declarator.type_annotation, &declarator.init) {
                // The program's own types are not known yet, and none of them
                // can cross to JavaScript: the value stays in the program.
                (Some(annotation), _) if is_own_type(&annotation.type_annotation) => continue,
                (
                    None,
                    Some(js::Expression::ObjectExpression(_) | js::Expression::ArrayExpression(_)),
                ) => continue,
                (Some(annotation), _) => self.value_type(&annotation.type_annotation)?,
                (None, Some(init)) => plain_type(init).ok_or_else(|| {
                    self.error(id.span, "cannot tell the type of this exported value")
                        .with_help("write it: `export const a: number = ...;`")
                })?,
                (None, None) => return Ok(()),
            };
            if !matches!(
                ty,
                Type::Number | Type::I32 | Type::String | Type::Boolean | Type::Text(_)
            ) {
                continue;
            }
            let pos = self.position(id.span);
            self.value_exports.push((id.name.to_string(), ty, pos));
        }
        Ok(())
    }

    /// The functions that give the values exported by `exported_value`.
    pub(crate) fn value_getters(&self) -> Vec<Function> {
        self.value_exports
            .iter()
            .map(|(written, ty, pos)| Function {
                name: format!("__tsrs_value_{written}"),
                type_params: Vec::new(),
                bounds: Vec::new(),
                exported: true,
                params: Vec::new(),
                return_type: ty.clone(),
                body: vec![Stmt {
                    pos: *pos,
                    kind: StmtKind::Return(Some(Expr {
                        pos: *pos,
                        kind: ExprKind::Global(self.own_name(written)),
                    })),
                }],
                pos: *pos,
                reassigned: HashSet::new(),
                captured: HashSet::new(),
                assigned_by_closures: HashSet::new(),
            })
            .collect()
    }
}

/// Is this a name that the program declares, as `User` in `const u: User`?
fn is_own_type(annotation: &js::TSType) -> bool {
    matches!(annotation, js::TSType::TSTypeReference(reference)
        if !matches!(&reference.type_name, js::TSTypeName::IdentifierReference(id)
            if matches!(id.name.as_str(), "i32" | "string" | "number" | "boolean")))
}
