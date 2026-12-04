//! `switch`.

use crate::ast::Case;
use crate::ast::Label;
use crate::ast::StmtKind;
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
            return Err(self
                .error(
                    node.discriminant.span(),
                    "`switch` is only supported on a variable, or the `kind` (or `type`, `tag`, ...) of one",
                )
                .with_help("copy the value into a `const` first, or use `if`"));
        };
        let subject = self.expression(subject)?;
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
            cases,
        })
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
