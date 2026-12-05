//! `switch`.

use crate::ast::Label;
use crate::ast::StmtKind;
use crate::ast::{Annotation, BindingId, Case, Expr, ExprKind, Stmt};
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;
use oxc_syntax::operator::UnaryOperator;
use std::collections::HashMap;

impl Lowerer {
    /// `switch (value.kind) { case "a": ... }`, or `switch (value)` where the
    /// value is a string or a number.
    pub(crate) fn switch(&mut self, node: &js::SwitchStatement) -> Lowered<StmtKind> {
        if Self::is_switch_true(node) {
            return self.switch_true(node);
        }
        let (subject, on_kind) = match node.discriminant.without_parentheses() {
            object @ Expression::Identifier(_) => (Some(object), None),
            Expression::StaticMemberExpression(member)
                if !member.optional
                    && crate::types::TAG_NAMES.contains(&member.property.name.as_str()) =>
            {
                let field = Some(member.property.name.to_string());
                match member.object.without_parentheses() {
                    object @ Expression::Identifier(_) => (Some(object), field),
                    _ => (None, field),
                }
            }
            _ => (None, None),
        };
        let Some(subject) = subject else {
            // Any other value is first put in a variable of its own.
            return self.switch_on_value(node);
        };
        // `switch (t.kind)`: a union told apart by `kind`, or else a plain property
        // that the checker copies into a variable, which is why one is made.
        let plain = match on_kind {
            Some(_) => Some(self.hidden_variable(node.discriminant.span())?),
            None => None,
        };
        let subject = self.expression(subject)?;
        self.switch_cases(node, subject, on_kind, plain)
    }

    /// The cases of a `switch` whose subject is lowered.
    fn switch_cases(
        &mut self,
        node: &js::SwitchStatement,
        subject: Expr,
        on_kind: Option<String>,
        plain: Option<(BindingId, String)>,
    ) -> Lowered<StmtKind> {
        if node.cases.is_empty() {
            return Err(self.error(node.span, "this `switch` has no cases"));
        }
        let id = self.switch_count;
        self.switch_count += 1;

        let mut cases = Vec::new();
        let mut tags = Vec::new();
        let mut is_default = false;
        let mut first = None;
        let last = node.cases.len() - 1;
        for (index, case) in node.cases.iter().enumerate() {
            let pos = *first.get_or_insert_with(|| self.position(case.span));
            match &case.test {
                None => is_default = true,
                Some(test) => {
                    let Some(label) = self
                        .enum_label(test.without_parentheses())
                        .or_else(|| label(test.without_parentheses()))
                    else {
                        let message = "each `case` must be a string or a number, written out";
                        return Err(self.error(test.span(), message));
                    };
                    tags.push((label, self.position(test.span())));
                }
            }
            // A label without statements shares the next one's body.
            if case.consequent.is_empty() && index != last {
                continue;
            }
            if is_default && index != last {
                return Err(self.error(case.span, "`default` must come last"));
            }
            self.scopes.push(HashMap::new());
            self.switch_depth += 1;
            let body = self.statements(&case.consequent);
            self.switch_depth -= 1;
            self.scopes.pop();
            cases.push(Case {
                tags: std::mem::take(&mut tags),
                is_default: std::mem::take(&mut is_default),
                body: body?,
                pos,
            });
            first = None;
        }
        Ok(StmtKind::Switch {
            id,
            subject: Box::new(subject),
            on_kind,
            plain,
            cases,
        })
    }

    /// A variable that no source can name.
    fn hidden_variable(&mut self, _span: oxc_span::Span) -> Lowered<(BindingId, String)> {
        let id = self.next_id;
        self.next_id += 1;
        Ok((id, "__switch".to_string()))
    }

    /// `switch (a.b)`, `switch (f())`: `{ const __switch = a.b; switch (__switch) { ... } }`.
    fn switch_on_value(&mut self, node: &js::SwitchStatement) -> Lowered<StmtKind> {
        let pos = self.position(node.span);
        let value = self.expression(&node.discriminant)?;
        let (id, name) = self.hidden_variable(node.discriminant.span())?;
        let subject = Expr {
            pos,
            kind: ExprKind::Variable {
                id,
                name: name.clone(),
            },
        };
        let switch = self.switch_cases(node, subject, None, None)?;
        let declaration = StmtKind::Let {
            id,
            name,
            ty: Annotation::FromValue { constant: false },
            value,
        };
        Ok(StmtKind::Block(vec![
            Stmt {
                pos,
                kind: declaration,
            },
            Stmt { pos, kind: switch },
        ]))
    }
}

/// A literal text or number.
fn label(test: &Expression) -> Option<Label> {
    match test {
        Expression::StringLiteral(literal) => {
            Some(Label::Text(literal.value.as_str()?.to_string()))
        }
        Expression::NumericLiteral(literal) => Some(Label::Number(literal.value)),
        Expression::UnaryExpression(node) if node.operator == UnaryOperator::UnaryNegation => {
            match node.argument.without_parentheses() {
                Expression::NumericLiteral(literal) => Some(Label::Number(-literal.value)),
                _ => None,
            }
        }
        _ => None,
    }
}
