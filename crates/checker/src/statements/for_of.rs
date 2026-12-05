//! `for ... of`.

use crate::narrow;
use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Type};

/// Is this `array.entries()`, which gives positions with items?
fn is_entries(iterable: &ast::Expr) -> bool {
    matches!(&iterable.kind, ExprKind::MethodCall { method, .. } if method == "entries")
}

impl Checker {
    pub(crate) fn for_of(
        &mut self,
        id: BindingId,
        name: &str,
        second: Option<&(BindingId, String)>,
        iterable: &ast::Expr,
        body: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        let iterable_ast = iterable;
        let (iterable, item, second) = match second {
            None => {
                let (iterable, item) = self.walked(iterable)?;
                (iterable, item, None)
            }
            Some((value_id, value_name)) => {
                let (map, key, value) = self.pairs(iterable)?;
                if matches!(&map.ty, Type::Array(item, _) if matches!(**item, Type::Tuple(_)))
                    && !is_entries(iterable)
                {
                    return self.for_of_pairs(
                        ((id, name), (*value_id, value_name)),
                        map,
                        iterable.pos.line,
                        body,
                    );
                }
                self.variables.insert(*value_id, value);
                let variable = self.loop_variable(*value_id, value_name);
                (map, key, Some(variable))
            }
        };
        self.variables.insert(id, item);
        let mut in_loop = HashSet::new();
        narrow::assigned(body, &mut in_loop);
        let entry = narrow::without(&self.narrowed, &in_loop);
        self.narrowed = entry.clone();
        // Inside `for (const k in r)`, `r[k]` is there, if neither is changed.
        let walked = match &iterable_ast.kind {
            ExprKind::ObjectView {
                object,
                view: ast::ObjectViewKind::InKeys,
            } => match &object.kind {
                ExprKind::Variable { id: record, .. }
                    if !self.reassigned.contains(&id)
                        && !self.reassigned.contains(record)
                        && !in_loop.contains(record) =>
                {
                    Some((*record, id))
                }
                _ => None,
            },
            _ => None,
        };
        self.present_keys.extend(walked);
        let checked_body = self.block(body);
        if walked.is_some() {
            self.present_keys.pop();
        }
        self.narrowed = entry;
        let first = self.loop_variable(id, name);
        Some(typed::StmtKind::ForOf {
            name: first.name,
            mutable: first.mutable,
            shared: first.shared,
            second,
            iterable,
            body: checked_body,
            label: None,
        })
    }

    fn loop_variable(&self, id: BindingId, name: &str) -> typed::LoopVariable {
        let shared = self.shared.contains(&id);
        typed::LoopVariable {
            name: name.to_string(),
            mutable: self.reassigned.contains(&id) && !shared,
            shared,
        }
    }

    /// `for (const [a, b] of pairs)` where `pairs` holds tuples of two items. Each
    /// tuple goes into a variable of its own, and the body starts by taking it
    /// apart.
    fn for_of_pairs(
        &mut self,
        names: ((BindingId, &str), (BindingId, &str)),
        pairs: typed::Expr,
        line: usize,
        body: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        let Type::Array(item, _) = &pairs.ty else {
            return None;
        };
        let Type::Tuple(parts) = &**item else {
            return None;
        };
        let (pair_type, parts) = ((**item).clone(), parts.clone());
        let hidden = format!("__pair{}", (names.0).0);
        let mut taken = Vec::new();
        for (at, (id, name)) in [names.0, names.1].into_iter().enumerate() {
            self.variables.insert(id, parts[at].clone());
            let variable = self.loop_variable(id, name);
            let object = typed::Expr {
                ty: pair_type.clone(),
                kind: typed::ExprKind::Variable(hidden.clone()),
            };
            taken.push(typed::Stmt {
                line,
                kind: typed::StmtKind::Let {
                    name: variable.name,
                    ty: parts[at].clone(),
                    mutable: variable.mutable,
                    shared: variable.shared,
                    value: typed::Expr {
                        ty: parts[at].clone(),
                        kind: typed::ExprKind::TupleItem {
                            object: Box::new(object),
                            at,
                        },
                    },
                },
            });
        }
        let mut in_loop = HashSet::new();
        narrow::assigned(body, &mut in_loop);
        let entry = narrow::without(&self.narrowed, &in_loop);
        self.narrowed = entry.clone();
        taken.extend(self.block(body));
        self.narrowed = entry;
        Some(typed::StmtKind::ForOf {
            name: hidden,
            mutable: false,
            shared: false,
            second: None,
            iterable: pairs,
            body: taken,
            label: None,
        })
    }
}
