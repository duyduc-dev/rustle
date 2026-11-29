//! Narrowing: knowing more about a variable at a given point than its declared
//! type says. A `number | string` may be known to be a `string` here, and a
//! `T | null` may be known not to be null.
//!
//! The checker keeps this knowledge as it walks a function. A check adds to it,
//! and so does assigning a value. It must never claim too much: generated code
//! relies on it.
//!
//! Only variables and parameters are narrowed. A property could be set to
//! something else through another handle or by any function call.

use std::collections::{BTreeSet, HashMap, HashSet};

use tsrs_frontend::ast::{self, BinaryOp, BindingId, ExprKind, StmtKind, Type, TypeTag, UnaryOp};

use crate::switch::switch_returns;
use crate::{Checker, has_break, is_endless, typed};

/// One kind of value, as `typeof`, a null check and a `kind` property tell them
/// apart.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Null,
    Number,
    String,
    Boolean,
    /// An object of this type.
    Object(String),
    /// Arrays and functions.
    Other,
}

pub(crate) type Kinds = BTreeSet<Kind>;

/// For each variable listed, the kinds it can still hold. One that is not listed
/// may hold anything its type allows.
pub(crate) type Narrowed = HashMap<BindingId, Kinds>;

/// Every kind a value of this type can be.
pub(crate) fn kinds_of(ty: &Type) -> Kinds {
    let kind = match ty {
        Type::Number | Type::I32 => Kind::Number,
        Type::String => Kind::String,
        Type::Boolean => Kind::Boolean,
        Type::Object(name) => Kind::Object(name.clone()),
        Type::Union(members) => return members.iter().flat_map(kinds_of).collect(),
        Type::Tagged(names) => return names.iter().cloned().map(Kind::Object).collect(),
        Type::Nullable(inner) => {
            let mut kinds = kinds_of(inner);
            kinds.insert(Kind::Null);
            return kinds;
        }
        _ => Kind::Other,
    };
    Kinds::from([kind])
}

pub(crate) fn tag_kind(tag: TypeTag) -> Kind {
    match tag {
        TypeTag::Number => Kind::Number,
        TypeTag::String => Kind::String,
        TypeTag::Boolean => Kind::Boolean,
    }
}

/// Can a check tell us more about a variable of this type?
pub(crate) fn can_narrow(ty: &Type) -> bool {
    matches!(ty, Type::Nullable(_) | Type::Union(_) | Type::Tagged(_))
}

/// The type of a variable declared as `declared` that can only hold `kinds`.
pub(crate) fn narrowed_type(declared: &Type, kinds: &Kinds) -> Type {
    let (inner, nullable) = match declared {
        Type::Nullable(inner) => (&**inner, true),
        other => (other, false),
    };
    let possible = |ty: &Type| !kinds_of(ty).is_disjoint(kinds);
    let narrowed = match inner {
        Type::Union(members) => {
            let mut kept: Vec<Type> = members.iter().filter(|m| possible(m)).cloned().collect();
            match kept.len() {
                // Only `null`, or nothing at all: leave the type alone.
                0 => return declared.clone(),
                1 => kept.remove(0),
                _ => Type::Union(kept),
            }
        }
        Type::Tagged(names) => {
            let mut kept: Vec<String> = names
                .iter()
                .filter(|name| kinds.contains(&Kind::Object((*name).clone())))
                .cloned()
                .collect();
            match kept.len() {
                0 => return declared.clone(),
                1 => Type::Object(kept.remove(0)),
                _ => Type::Tagged(kept),
            }
        }
        single if possible(single) => single.clone(),
        _ => return declared.clone(),
    };
    if nullable && kinds.contains(&Kind::Null) {
        Type::Nullable(Box::new(narrowed))
    } else {
        narrowed
    }
}

/// What is known when both of these are true.
pub(crate) fn both(a: &Narrowed, b: &Narrowed) -> Narrowed {
    let mut known = a.clone();
    for (id, kinds) in b {
        known
            .entry(*id)
            .and_modify(|held| held.retain(|kind| kinds.contains(kind)))
            .or_insert_with(|| kinds.clone());
    }
    known
}

/// What is known when one of these is true, but not which.
pub(crate) fn either(a: &Narrowed, b: &Narrowed) -> Narrowed {
    a.iter()
        .filter_map(|(id, kinds)| b.get(id).map(|other| (*id, kinds | other)))
        .collect()
}

/// Forgets what was known about these variables.
pub(crate) fn without(known: &Narrowed, forgotten: &HashSet<BindingId>) -> Narrowed {
    known
        .iter()
        .filter(|(id, _)| !forgotten.contains(id))
        .map(|(id, kinds)| (*id, kinds.clone()))
        .collect()
}

/// What a condition proves about variables: when it is true, and when it is false.
#[derive(Default)]
pub(crate) struct Facts {
    pub when_true: Narrowed,
    pub when_false: Narrowed,
}

impl Facts {
    /// The facts of the opposite condition.
    fn negated(self) -> Facts {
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
                let facts = match (&left.kind, &right.kind) {
                    (ExprKind::Variable { id, .. }, ExprKind::Null)
                    | (ExprKind::Null, ExprKind::Variable { id, .. }) => {
                        self.check_of(*id, Kinds::from([Kind::Null]))
                    }
                    _ => match kind_test(left, right) {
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
                let ExprKind::Variable { id, .. } = value.kind else {
                    return Facts::default();
                };
                let facts = self.check_of(id, Kinds::from([tag_kind(*tag)]));
                if *negated { facts.negated() } else { facts }
            }
            ExprKind::Unary {
                op: UnaryOp::Not,
                operand,
            } => self.facts(operand).negated(),
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => {
                let (a, b) = (self.facts(left), self.facts(right));
                // False because `a` was false, or `a` true and `b` false.
                let right_failed = both(&a.when_true, &b.when_false);
                Facts {
                    when_false: either(&a.when_false, &right_failed),
                    when_true: both(&a.when_true, &b.when_true),
                }
            }
            ExprKind::Binary {
                op: BinaryOp::Or,
                left,
                right,
            } => {
                let (a, b) = (self.facts(left), self.facts(right));
                // True because `a` was true, or `a` false and `b` true.
                let right_passed = both(&a.when_false, &b.when_true);
                Facts {
                    when_true: either(&a.when_true, &right_passed),
                    when_false: both(&a.when_false, &b.when_false),
                }
            }
            _ => Facts::default(),
        }
    }

    /// The facts from `object.kind === tag`.
    fn kind_facts(&self, object: &ast::Expr, tag: &str) -> Facts {
        let ExprKind::Variable { id, .. } = object.kind else {
            return Facts::default();
        };
        let declared = match self.variables.get(&id) {
            Some(Type::Nullable(inner)) => &**inner,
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

    /// The facts from a check that is true when a variable holds one of `kinds`.
    fn check_of(&self, id: BindingId, kinds: Kinds) -> Facts {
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

    /// After `x = value`, records what `x` can now hold.
    pub(crate) fn note_assigned(
        &mut self,
        id: BindingId,
        value: &ast::Expr,
        checked: Option<&typed::Expr>,
    ) {
        let declared = &self.variables[&id];
        if !can_narrow(declared) || self.assigned_by_closures.contains(&id) {
            return;
        }
        // If the value was rejected, assume it was not `null`, to avoid more
        // errors.
        let kinds = match checked {
            Some(checked) => self.kinds_given(value, checked),
            None => {
                let mut kinds = kinds_of(declared);
                kinds.remove(&Kind::Null);
                kinds
            }
        };
        self.narrowed.insert(id, kinds);
    }
}

/// Every variable assigned anywhere in these statements.
pub(crate) fn assigned(statements: &[ast::Stmt], found: &mut HashSet<BindingId>) {
    for statement in statements {
        match &statement.kind {
            StmtKind::Assign { id, .. } => {
                found.insert(*id);
            }
            StmtKind::If {
                then_body,
                else_body,
                ..
            } => {
                assigned(then_body, found);
                if let Some(else_body) = else_body {
                    assigned(else_body, found);
                }
            }
            StmtKind::Loop {
                init, update, body, ..
            } => {
                assigned(init, found);
                assigned(body, found);
                if let Some(update) = update {
                    assigned(std::slice::from_ref(&**update), found);
                }
            }
            StmtKind::ForOf { body, .. } | StmtKind::Block(body) => assigned(body, found),
            StmtKind::Switch { cases, .. } => {
                for case in cases {
                    assigned(&case.body, found);
                }
            }
            _ => {}
        }
    }
}

/// Do these statements always jump away, so that the code after them is not
/// reached from here? `exhaustive` lists the `switch` statements known to always
/// match a case.
pub(crate) fn jumps_away(exhaustive: &HashSet<usize>, statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::Block(body) => jumps_away(exhaustive, body),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => jumps_away(exhaustive, then_body) && jumps_away(exhaustive, else_body),
        StmtKind::Loop {
            condition, body, ..
        } => is_endless(condition.as_ref()) && !has_break(body),
        // A `break` here only leaves the `switch`.
        StmtKind::Switch { id, cases, .. } => {
            switch_returns(exhaustive, *id, cases)
                || exhaustive.contains(id)
                    && cases
                        .iter()
                        .all(|case| jumps_away(exhaustive, &case.body) && !has_break(&case.body))
        }
        _ => false,
    })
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
