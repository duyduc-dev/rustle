//! What is switched on: a variable that holds a union of objects.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::BTreeSet;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Pos, Type};

pub(crate) struct Subject<'a> {
    pub(crate) variable: BindingId,
    pub(crate) name: &'a str,
    /// Its type as declared.
    pub(crate) declared: Type,
    /// Every member of the union.
    pub(crate) all: Vec<String>,
    /// The members it can still be here.
    pub(crate) possible: BTreeSet<String>,
    /// The property switched on: `kind`, `type`, ...
    pub(crate) field: String,
}

impl Checker {
    pub(crate) fn switch_subject<'a>(
        &mut self,
        pos: Pos,
        subject: &'a ast::Expr,
        field: &str,
    ) -> Option<Subject<'a>> {
        let ExprKind::Variable { id: variable, name } = &subject.kind else {
            return self.fail(
                pos,
                "`switch` is only supported on the `kind` of a variable",
            );
        };
        let variable = *variable;
        // Reported already, where it was declared.
        if self.failed.contains(&variable) {
            return None;
        }
        let current = self.read(variable, name);
        if matches!(current.ty, Type::Nullable(..)) {
            return self.may_be_null(subject, &current.ty);
        }
        let declared = self.variables[&variable].clone();
        let all = match &declared {
            Type::Nullable(inner, _) => &**inner,
            other => other,
        };
        let Type::Tagged(all) = all else {
            let message = match &current.ty {
                Type::Object(owner) if self.tag_of(owner).is_some() => {
                    format!("`{name}` is always a `{owner}`, so there is nothing to `switch` on")
                }
                other => format!(
                    "`switch` needs a union of types with a `{field}`, found `{}`",
                    type_name(other)
                ),
            };
            return self.fail(pos, message);
        };
        if self.union_field(all) != field {
            let message = format!(
                "`{name}` is told apart by `{}`, not `{field}`",
                self.union_field(all)
            );
            return self.fail(pos, message);
        }
        // What it can still be here.
        let possible = match &current.ty {
            Type::Tagged(members) => members.iter().cloned().collect(),
            Type::Object(member) => BTreeSet::from([member.clone()]),
            _ => all.iter().cloned().collect(),
        };
        Some(Subject {
            variable,
            name,
            all: all.clone(),
            declared,
            possible,
            field: field.to_string(),
        })
    }
}

impl Checker {
    /// Is this a variable holding an object that is no member of a union, so that its
    /// `kind` is a property like any other?
    pub(crate) fn is_plain_object(&self, subject: &ast::Expr) -> bool {
        let ExprKind::Variable { id, .. } = &subject.kind else {
            return false;
        };
        let Some(declared) = self.variables.get(id) else {
            return false;
        };
        let inner = match declared {
            Type::Nullable(inner, _) => &**inner,
            other => other,
        };
        matches!(inner, Type::Object(owner) if self.tag_of(owner).is_none())
    }

    /// `switch (t.kind)` on a plain property: `{ const __switch = t.kind; switch
    /// (__switch) { ... } }`.
    pub(crate) fn switch_on_property(
        &mut self,
        pos: Pos,
        id: usize,
        subject: &ast::Expr,
        field: &str,
        (hidden, name): &(BindingId, String),
        cases: &[ast::Case],
    ) -> Option<typed::StmtKind> {
        let value = ast::Expr {
            pos: subject.pos,
            kind: ExprKind::Member {
                object: Box::new(subject.clone()),
                property: field.to_string(),
            },
        };
        let variable = ast::Expr {
            pos: subject.pos,
            kind: ExprKind::Variable {
                id: *hidden,
                name: name.clone(),
            },
        };
        let block = vec![
            ast::Stmt {
                pos,
                kind: ast::StmtKind::Let {
                    id: *hidden,
                    name: name.clone(),
                    ty: ast::Annotation::FromValue { constant: false },
                    value,
                },
            },
            ast::Stmt {
                pos,
                kind: ast::StmtKind::Switch {
                    id,
                    subject: Box::new(variable),
                    on_kind: None,
                    plain: None,
                    cases: cases.to_vec(),
                },
            },
        ];
        Some(typed::StmtKind::Block(self.block(&block)))
    }
}
