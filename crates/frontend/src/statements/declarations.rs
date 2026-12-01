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
            if let BindingPattern::ObjectPattern(object) = &declarator.id {
                self.destructured(declarator, object, out)?;
                continue;
            }
            let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                let message = "only objects can be destructured here";
                return Err(self.error(declarator.span, message));
            };
            let name = id.name.as_str();
            if declarator.definite {
                return Err(self.error(declarator.span, "`!` declarations are not supported"));
            }
            let ty = match &declarator.type_annotation {
                Some(annotation) => {
                    Annotation::Written(self.value_type(&annotation.type_annotation)?)
                }
                None => Annotation::FromValue {
                    constant: declaration.kind == VariableDeclarationKind::Const,
                },
            };
            let Some(init) = &declarator.init else {
                return Err(self.error(
                    declarator.span,
                    format!("variable `{name}` needs an initial value"),
                ));
            };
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
