//! What a condition proves.

use crate::narrow::Kind;
use crate::narrow::Kinds;
use crate::narrow::Narrowed;
use crate::narrow::both;
use crate::narrow::can_narrow;
use crate::narrow::drop_globals;
use crate::narrow::either;
use crate::narrow::kinds_of;
use crate::narrow::may_run_code;
use crate::narrow::tag_kind;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, BindingId, ExprKind, Type, UnaryOp};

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
) -> Option<(&'a ast::Expr, String)> {
    let test = |member: &'a ast::Expr, text: &ast::Expr| match (&member.kind, &text.kind) {
        (ExprKind::Member { object, property }, ExprKind::String(units)) if property == "kind" => {
            Some((&**object, String::from_utf16(units).ok()?))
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
                let facts = match target {
                    Some(id) => self.check_of(id, Kinds::from([Kind::Null])),
                    None => match kind_test(left, right) {
                        Some((object, tag)) => self.kind_facts(object, &tag),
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
            ExprKind::Unary {
                op: UnaryOp::Not,
                operand,
            } => self.facts(operand).negated(),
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

    /// The facts from `object.kind === tag`.
    pub(crate) fn kind_facts(&self, object: &ast::Expr, tag: &str) -> Facts {
        let Some(id) = self.narrowing_id(object) else {
            return Facts::default();
        };
        let declared = match self.variables.get(&id) {
            Some(Type::Nullable(inner, _)) => &**inner,
            Some(other) => other,
            None => return Facts::default(),
        };
        let Type::Tagged(members) = declared else {
            return Facts::default();
        };
        match self.member_with_tag(members, tag) {
            Some(member) => self.check_of(id, Kinds::from([Kind::Object(member)])),
            None => Facts::default(),
        }
    }

    /// What `if (x)` proves. True, `x` is there. False, it is `null` only if
    /// what it may hold otherwise always counts as true: `0` and `""` do not.
    fn truthy_facts(&self, id: BindingId) -> Facts {
        let Some(Type::Nullable(inner, _)) = self.variables.get(&id) else {
            return Facts::default();
        };
        let counts_always = matches!(
            **inner,
            Type::Object(_)
                | Type::Tagged(_)
                | Type::Array(..)
                | Type::Map(..)
                | Type::Record(..)
                | Type::Set(_)
                | Type::Function { .. }
                | Type::Element
                | Type::Input
                | Type::KeyboardEvent
                | Type::SubmitEvent
        );
        let mut facts = self.check_of(id, Kinds::from([Kind::Null])).negated();
        if !counts_always {
            facts.when_false = Narrowed::default();
        }
        facts
    }

    /// The facts from a check that is true when a variable holds one of `kinds`.
    pub(crate) fn check_of(&self, id: BindingId, kinds: Kinds) -> Facts {
        let Some(declared) = self.variables.get(&id) else {
            return Facts::default();
        };
        // A closure may change it at any call, so nothing is ever known about it.
        if !can_narrow(declared) || self.assigned_by_closures.contains(&id) {
            return Facts::default();
        }
        let all = kinds_of(declared);
        Facts {
            when_true: Narrowed::from([(id, &all & &kinds)]),
            when_false: Narrowed::from([(id, &all - &kinds)]),
        }
    }

    /// What a variable can hold after being given `checked`, which came from
    /// `value`.
    pub(crate) fn kinds_given(&self, value: &ast::Expr, checked: &typed::Expr) -> Kinds {
        let mut kinds = match &checked.kind {
            // The same value seen as another type: it is of a kind both allow.
            typed::ExprKind::Convert(inner)
            | typed::ExprKind::Wrap(inner)
            | typed::ExprKind::WidenNullable(inner) => {
                &kinds_of(&checked.ty) & &kinds_of(&inner.ty)
            }
            typed::ExprKind::Null => Kinds::from([Kind::Null]),
            _ => kinds_of(&checked.ty),
        };
        if let ExprKind::Variable { id, .. } = &value.kind
            && let Some(known) = self.narrowed.get(id)
        {
            kinds.retain(|kind| known.contains(kind));
        }
        kinds
    }
}
