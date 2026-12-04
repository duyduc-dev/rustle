//! What a condition proves.

use crate::narrow::Kinds;
use crate::narrow::Narrowed;
use crate::narrow::both;
use crate::narrow::drop_globals;
use crate::narrow::either;
use crate::narrow::may_run_code;
use crate::narrow::tag_kind;
use crate::state::Checker;
use tsrs_frontend::ast::{self, BinaryOp, ExprKind, UnaryOp};

/// What a condition proves about variables: when it is true, and when it is false.
#[derive(Default)]
pub(crate) struct Facts {
    pub when_true: Narrowed,
    pub when_false: Narrowed,
}

/// For `x.kind === "..."`, either way around: `x` and the text.
pub(crate) fn kind_test<'a>(
    left: &'a ast::Expr,
    right: &'a ast::Expr,
) -> Option<(&'a ast::Expr, &'a str, String, bool)> {
    let test = |member: &'a ast::Expr, text: &ast::Expr| match (&member.kind, &text.kind) {
        (ExprKind::Member { object, property }, ExprKind::String(units)) => Some((
            &**object,
            property.as_str(),
            String::from_utf16(units).ok()?,
            false,
        )),
        // `x.ok === true`: the tag "true" of a boolean.
        (ExprKind::Member { object, property }, ExprKind::Boolean(flag)) => {
            Some((&**object, property.as_str(), flag.to_string(), true))
        }
        _ => None,
    };
    test(left, right).or_else(|| test(right, left))
}

impl Facts {
    /// The facts of the opposite condition.
    pub(crate) fn negated(self) -> Facts {
        Facts {
            when_true: self.when_false,
            when_false: self.when_true,
        }
    }
}

impl Checker {
    pub(crate) fn facts(&self, condition: &ast::Expr) -> Facts {
        match &condition.kind {
            ExprKind::Binary {
                op: op @ (BinaryOp::Equal | BinaryOp::NotEqual),
                left,
                right,
            } => {
                // `x === null` or `x.kind === "..."`, either way around.
                let nothing = |expr: &ast::Expr| {
                    matches!(
                        expr.kind,
                        ExprKind::Null | ExprKind::Undefined | ExprKind::NullOrUndefined
                    )
                };
                let target = if nothing(right) {
                    self.narrowing_id(left)
                } else if nothing(left) {
                    self.narrowing_id(right)
                } else {
                    None
                };
                let literal = |expr: &ast::Expr| match &expr.kind {
                    ExprKind::String(units) => Some(units.clone()),
                    _ => None,
                };
                let text_target = match (self.narrowing_id(left), literal(right)) {
                    (Some(id), Some(text)) => Some((id, text)),
                    _ => match (self.narrowing_id(right), literal(left)) {
                        (Some(id), Some(text)) => Some((id, text)),
                        _ => None,
                    },
                };
                let facts = match target {
                    Some(id) => {
                        let written = if nothing(right) { right } else { left };
                        self.check_of(id, self.nothing_kinds(id, written))
                    }
                    None if text_target.is_some() => {
                        let (id, text) = text_target.expect("just checked");
                        self.text_facts(id, &text)
                    }
                    None => match kind_test(left, right) {
                        Some((object, field, tag, boolean)) => {
                            self.kind_facts(object, field, &tag, boolean)
                        }
                        None => return Facts::default(),
                    },
                };
                match op {
                    BinaryOp::Equal => facts,
                    _ => facts.negated(),
                }
            }
            ExprKind::TypeofIs {
                value,
                tag,
                negated,
            } => {
                let Some(id) = self.narrowing_id(value) else {
                    return Facts::default();
                };
                let facts = self.check_of(id, Kinds::from([tag_kind(*tag)]));
                if *negated { facts.negated() } else { facts }
            }
            ExprKind::InstanceOf { value, class } => self.instance_facts(value, class),
            ExprKind::In { key, object } => match &key.kind {
                ExprKind::String(units) => self.in_facts(object, &String::from_utf16_lossy(units)),
                _ => Facts::default(),
            },
            ExprKind::Unary {
                op: UnaryOp::Not,
                operand,
            } => self.facts(operand).negated(),
            // `if (x.ok)`, where `ok` is a boolean tag.
            ExprKind::Member { object, property } => {
                self.kind_facts(object, property, "true", true)
            }
            ExprKind::Variable { .. } | ExprKind::Global(_) => match self.narrowing_id(condition) {
                Some(id) => self.truthy_facts(id),
                None => Facts::default(),
            },
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => {
                let (a, b) = (self.facts(left), self.facts(right));
                // What `a` proved about a global does not last through a `b` that
                // runs the program's code.
                let a_true = if may_run_code(right) {
                    drop_globals(&a.when_true)
                } else {
                    a.when_true.clone()
                };
                // False because `a` was false, or `a` true and `b` false.
                let right_failed = both(&a_true, &b.when_false);
                Facts {
                    when_false: either(&a.when_false, &right_failed),
                    when_true: both(&a_true, &b.when_true),
                }
            }
            ExprKind::Binary {
                op: BinaryOp::Or,
                left,
                right,
            } => {
                let (a, b) = (self.facts(left), self.facts(right));
                let a_false = if may_run_code(right) {
                    drop_globals(&a.when_false)
                } else {
                    a.when_false.clone()
                };
                // True because `a` was true, or `a` false and `b` true.
                let right_passed = both(&a_false, &b.when_true);
                Facts {
                    when_true: either(&a.when_true, &right_passed),
                    when_false: both(&a_false, &b.when_false),
                }
            }
            _ => Facts::default(),
        }
    }
}
