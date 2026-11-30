//! Loops.

use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{
    self as js, BindingPattern, ForStatementInit, ForStatementLeft, Statement,
    VariableDeclarationKind,
};
use oxc_span::GetSpan;
use std::collections::HashMap;

impl Lowerer {
    pub(crate) fn loop_body(&mut self, statement: &Statement) -> Lowered<Vec<Stmt>> {
        self.loop_depth += 1;
        let body = self.body(statement);
        self.loop_depth -= 1;
        body
    }

    pub(crate) fn for_loop(&mut self, node: &js::ForStatement) -> Lowered<StmtKind> {
        // The loop variable lives in a scope that wraps the whole loop.
        self.scopes.push(HashMap::new());
        let mut init = Vec::new();
        match &node.init {
            Some(ForStatementInit::VariableDeclaration(declaration)) => {
                self.predeclare(declaration)?;
                self.declaration(declaration, &mut init)?;
            }
            Some(other) => {
                let expression = other.as_expression().expect("not a declaration");
                init.push(self.effect(expression)?);
            }
            None => {}
        }
        let condition = match &node.test {
            Some(test) => Some(self.expression(test)?),
            None => None,
        };
        let body = self.loop_body(&node.body)?;
        let update = match &node.update {
            Some(update) => {
                let arrows = self.arrow_count;
                let lowered = self.effect(update)?;
                // `??=` is an `if`, which an update cannot be.
                if matches!(lowered.kind, StmtKind::If { .. }) {
                    return Err(self.error(
                        update.span(),
                        "`??=` cannot be written in the update of a `for`",
                    ));
                }
                if self.arrow_count != arrows {
                    return Err(self.error(
                        update.span(),
                        "an arrow function cannot be written in the update of a `for`",
                    ));
                }
                Some(Box::new(lowered))
            }
            None => None,
        };
        self.scopes.pop();
        Ok(StmtKind::Loop {
            init,
            condition,
            update,
            body,
        })
    }

    pub(crate) fn for_of(&mut self, node: &js::ForOfStatement) -> Lowered<StmtKind> {
        if node.r#await {
            return Err(self.error(node.span, "`for await` is not supported"));
        }
        let ForStatementLeft::VariableDeclaration(declaration) = &node.left else {
            return Err(self.error(
                node.left.span(),
                "declare the loop variable here: `for (const item of items)`",
            ));
        };
        let supported = matches!(
            declaration.kind,
            VariableDeclarationKind::Let | VariableDeclarationKind::Const
        );
        if !supported || declaration.declare {
            return Err(self.error(declaration.span, "use `const` or `let` here"));
        }
        let declarator = &declaration.declarations[0];
        let BindingPattern::BindingIdentifier(id) = &declarator.id else {
            return Err(self.error(declarator.span, "destructuring is not supported yet"));
        };
        if declarator.type_annotation.is_some() {
            return Err(self.error(
                declarator.span,
                "the loop variable of `for ... of` cannot have a type annotation",
            ));
        }
        let name = id.name.as_str();
        self.scopes.push(HashMap::new());
        self.predeclare(declaration)?;
        // The variable is declared but not yet set while the list is evaluated,
        // so `for (const a of a)` is an error, as in JS.
        let iterable = self.expression(&node.right)?;
        self.mark_initialized(name);
        let binding = self.variable(name, id.span)?;
        let body = self.loop_body(&node.body)?;
        self.scopes.pop();
        Ok(StmtKind::ForOf {
            id: binding.id,
            name: name.to_string(),
            iterable,
            body,
        })
    }
}
