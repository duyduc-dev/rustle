//! `switch`.

use crate::ast::Case;
use crate::ast::StmtKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;
use std::collections::HashMap;

impl Lowerer {
    /// `switch (value.kind) { case "a": ... }`
    pub(crate) fn switch(&mut self, node: &js::SwitchStatement) -> Lowered<StmtKind> {
        let subject = match node.discriminant.without_parentheses() {
            Expression::StaticMemberExpression(member)
                if !member.optional && member.property.name.as_str() == "kind" =>
            {
                match member.object.without_parentheses() {
                    object @ Expression::Identifier(_) => Some(object),
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(subject) = subject else {
            return Err(self
                .error(
                    node.discriminant.span(),
                    "`switch` is only supported on the `kind` of a variable",
                )
                .with_help("write `switch (shape.kind)`, or use `if`"));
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
                    let text = match test.without_parentheses() {
                        Expression::StringLiteral(literal) => literal.value.as_str(),
                        _ => None,
                    };
                    let Some(text) = text else {
                        return Err(self.error(test.span(), "each `case` must be a string"));
                    };
                    tags.push((text.to_string(), self.position(test.span())));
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
            cases,
        })
    }
}
