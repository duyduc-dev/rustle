//! Loops.

use crate::ast::BindingId;
use crate::ast::Stmt;
use crate::ast::StmtKind;
use crate::ast::{Expr, ExprKind, ObjectViewKind};
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::statements::bound_names;
use oxc_ast::ast::{
    self as js, BindingPattern, Expression, ForStatementInit, ForStatementLeft, Statement,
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
            label: None,
        })
    }

    pub(crate) fn for_of(&mut self, node: &js::ForOfStatement) -> Lowered<StmtKind> {
        if node.r#await {
            return Err(self.error(node.span, "`for await` is not supported"));
        }
        self.for_each(&node.left, &node.right, &node.body, false)
    }

    /// `for (const key in record)` is `for (const key of Object.keys(record))`:
    /// the keys are taken before the first turn.
    pub(crate) fn for_in(&mut self, node: &js::ForInStatement) -> Lowered<StmtKind> {
        self.for_each(&node.left, &node.right, &node.body, true)
    }

    /// `for ... of`, and `for ... in` when `keys` is set.
    fn for_each(
        &mut self,
        left: &ForStatementLeft,
        right: &Expression,
        body: &Statement,
        keys: bool,
    ) -> Lowered<StmtKind> {
        let (word, example) = if keys {
            ("in", "for (const key in record)")
        } else {
            ("of", "for (const item of items)")
        };
        let ForStatementLeft::VariableDeclaration(declaration) = left else {
            return Err(self.error(
                left.span(),
                format!("declare the loop variable here: `{example}`"),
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
        if declarator.type_annotation.is_some() {
            return Err(self.error(
                declarator.span,
                format!("the loop variable of `for ... {word}` cannot have a type annotation"),
            ));
        }
        self.scopes.push(HashMap::new());
        self.predeclare(declaration)?;
        // The variables are declared but not yet set while the list is evaluated,
        // so `for (const a of a)` is an error, as in JS.
        let mut iterable = self.expression(right)?;
        if keys {
            iterable = Expr {
                pos: iterable.pos,
                kind: ExprKind::ObjectView {
                    object: Box::new(iterable),
                    view: ObjectViewKind::InKeys,
                },
            };
            if !matches!(declarator.id, BindingPattern::BindingIdentifier(_)) {
                let message = format!("the loop variable of `for ... in` is a name: `{example}`");
                return Err(self.error(declarator.id.span(), message));
            }
        }
        let lowered = match &declarator.id {
            BindingPattern::BindingIdentifier(id) => {
                let (id, name) = self.loop_name(id)?;
                (id, name, None, self.loop_body(body)?)
            }
            BindingPattern::ArrayPattern(pattern) => {
                let names = bound_names(&declarator.id);
                let [key, value] = names[..] else {
                    let message = "a map gives pairs: write `for (const [key, value] of map)`";
                    return Err(self.error(pattern.span, message));
                };
                if pattern.rest.is_some() || pattern.elements.len() != 2 {
                    return Err(self.error(pattern.span, "this pattern is not supported"));
                }
                let (id, name) = self.loop_name(key)?;
                let second = self.loop_name(value)?;
                (id, name, Some(second), self.loop_body(body)?)
            }
            BindingPattern::ObjectPattern(pattern) => {
                // The item gets a name of its own, and the body begins by taking
                // it apart.
                let pos = self.position(pattern.span);
                let (source, id) = self.held_value("__source", pos);
                let name = format!("__source{id}");
                let mut taken = Vec::new();
                self.parts(&declarator.id, &source, &mut taken)?;
                taken.extend(self.loop_body(body)?);
                (id, name, None, taken)
            }
            other => return Err(self.error(other.span(), "this pattern is not supported")),
        };
        self.scopes.pop();
        let (id, name, second, body) = lowered;
        Ok(StmtKind::ForOf {
            id,
            name,
            second,
            iterable,
            body,
            label: None,
        })
    }

    /// Declares one variable of a `for ... of` as set.
    fn loop_name(&mut self, id: &js::BindingIdentifier) -> Lowered<(BindingId, String)> {
        let name = id.name.as_str();
        self.mark_initialized(name);
        let binding = self.variable(name, id.span)?;
        Ok((binding.id, name.to_string()))
    }
}
