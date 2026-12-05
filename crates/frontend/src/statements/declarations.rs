//! `let` and `const`.

use crate::ast::Annotation;
use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, BindingPattern, VariableDeclarationKind};

impl Lowerer {
    pub(crate) fn declaration(
        &mut self,
        declaration: &js::VariableDeclaration,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        match declaration.kind {
            VariableDeclarationKind::Let | VariableDeclarationKind::Const => {}
            VariableDeclarationKind::Var => {
                return Err(self.error(
                    declaration.span,
                    "`var` is not supported: use `let` or `const`",
                ));
            }
            _ => return Err(self.error(declaration.span, "`using` is not supported")),
        }
        if declaration.declare {
            return Err(self.error(declaration.span, "`declare` is not supported"));
        }
        for declarator in &declaration.declarations {
            let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                self.destructured(declarator, out)?;
                continue;
            };
            let name = id.name.as_str();
            if declarator.definite {
                return Err(self.error(declarator.span, "`!` declarations are not supported"));
            }
            let ty = match &declarator.type_annotation {
                Some(annotation) => {
                    Annotation::Written(self.value_type(&annotation.type_annotation)?)
                }
                None => self
                    .null_start(declarator)
                    .unwrap_or(Annotation::FromValue {
                        constant: declaration.kind == VariableDeclarationKind::Const,
                    }),
            };
            let Some(init) = &declarator.init else {
                return Err(self.error(
                    declarator.span,
                    format!("variable `{name}` needs an initial value"),
                ));
            };
            // `const f = (k: number): number => ... f(k - 1)`: an arrow function that
            // calls itself.
            if let js::Expression::ArrowFunctionExpression(arrow) = init
                && super::nested_functions::mentions(arrow, name)
            {
                let constant = declaration.kind == VariableDeclarationKind::Const;
                self.recursive_arrow(arrow, id, constant, ty, out)?;
                continue;
            }
            let value = self.expression(init)?;
            self.mark_initialized(name);
            let binding = self.variable(name, id.span)?;
            out.push(Stmt {
                pos: self.position(declarator.span),
                kind: StmtKind::Let {
                    id: binding.id,
                    name: name.to_string(),
                    ty,
                    value,
                },
            });
        }
        Ok(())
    }
}
