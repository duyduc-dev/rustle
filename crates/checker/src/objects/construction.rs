//! Following a constructor until every field has a value and `this` exists.

use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, Type};

/// The state of the constructor being checked.
pub(crate) struct Construction {
    /// Fields without a value so far. Empty once `this` exists.
    pub(crate) unset: HashSet<String>,
    /// Set once `this` has been created.
    pub(crate) complete: bool,
    /// Locals standing in for fields that are assigned a second time.
    pub(crate) changed: HashSet<String>,
}

/// The local variable that holds a field while a constructor runs.
pub(crate) fn field_local(field: &str) -> String {
    format!("__this_{field}")
}

/// `let __this_field = value;`
pub(crate) fn local(line: usize, field: &str, ty: &Type, value: typed::Expr) -> typed::Stmt {
    typed::Stmt {
        line,
        kind: typed::StmtKind::Let {
            name: field_local(field),
            ty: ty.clone(),
            mutable: false,
            shared: false,
            value,
        },
    }
}

impl Checker {
    /// Once every field has a value, creates `this`.
    pub(crate) fn complete_if_ready(
        &mut self,
        declaration: &ast::TypeDecl,
        line: usize,
        body: &mut Vec<typed::Stmt>,
    ) {
        let Some(construction) = &mut self.constructor else {
            return;
        };
        if construction.complete || !construction.unset.is_empty() {
            return;
        }
        construction.complete = true;
        let fields = declaration
            .fields
            .iter()
            .map(|field| {
                let value = typed::Expr {
                    ty: field.ty.clone(),
                    kind: typed::ExprKind::Variable(field_local(&field.name)),
                };
                (field.name.clone(), value)
            })
            .collect();
        body.push(typed::Stmt {
            line,
            kind: typed::StmtKind::Construct {
                class: declaration.name.clone(),
                fields,
            },
        });
    }

    /// Is this a constructor that has not created `this` yet?
    pub(crate) fn building(&self) -> bool {
        self.constructor
            .as_ref()
            .is_some_and(|construction| !construction.complete)
    }

    pub(crate) fn is_unset(&self, field: &str) -> bool {
        self.constructor
            .as_ref()
            .is_some_and(|construction| construction.unset.contains(field))
    }
}
