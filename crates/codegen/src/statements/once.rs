//! Reading a variable of the top level once for a whole loop.
//!
//! Each read of such a variable looks it up and takes a new handle, which in a
//! loop over an array costs several times as much as the work itself. Where the
//! loop cannot give the variable another value, it is read before the loop.

use crate::generator::Generator;
use crate::names::global_name;
use crate::recursion::expressions;
use crate::walk::{children, every_statement};
use std::collections::{BTreeMap, HashSet};
use tsrs_checker::typed::{Expr, ExprKind, Stmt, StmtKind, Type};

/// The local variable that holds what was read.
pub(crate) fn once_name(name: &str) -> String {
    // Source names cannot start with `__`.
    format!("__once_{name}")
}

/// The variables that have their values before any function of the program can
/// run: those given one before the first value that calls anything.
pub(crate) fn ready_early(initializer: &[Stmt]) -> HashSet<String> {
    initializer
        .iter()
        .take_while(|statement| {
            let mut found = Vec::new();
            expressions(std::slice::from_ref(*statement), &mut found);
            !found.into_iter().any(calls_something)
        })
        .filter_map(|statement| match &statement.kind {
            StmtKind::AssignGlobal { name, .. } => Some(name.clone()),
            _ => None,
        })
        .collect()
}

/// Could evaluating this run code of the program, which might assign a variable?
fn calls_something(expr: &Expr) -> bool {
    let here = matches!(
        expr.kind,
        ExprKind::Call { .. }
            | ExprKind::Apply { .. }
            | ExprKind::New { .. }
            | ExprKind::MethodCall { .. }
            | ExprKind::ArrayCall { .. }
            // Changing the page can run listeners.
            | ExprKind::Dom { .. }
    );
    here || children(expr).into_iter().any(calls_something)
}

impl Generator {
    /// Before a loop: reads what can be read once, in a block that `end_once`
    /// closes. Returns the names of those variables.
    pub(crate) fn read_once(&mut self, statement: &Stmt) -> Vec<String> {
        let found = self.unchanging(statement);
        if found.is_empty() {
            return Vec::new();
        }
        self.line("{");
        self.depth += 1;
        self.line("// Read once: the loop cannot give them other values.");
        for (name, ty) in &found {
            let ty = self.type_text(ty);
            let (local, global) = (once_name(name), global_name(name));
            self.line(&format!("let {local}: {ty} = {global}.read();"));
            self.once.insert(name.clone());
        }
        found.into_keys().collect()
    }

    pub(crate) fn end_once(&mut self, names: Vec<String>) {
        if names.is_empty() {
            return;
        }
        for name in names {
            self.once.remove(&name);
        }
        self.depth -= 1;
        self.line("}");
    }

    /// The variables that the loop reads and cannot change, with their types.
    fn unchanging(&self, statement: &Stmt) -> BTreeMap<String, Type> {
        let mut pending = Vec::new();
        expressions(std::slice::from_ref(statement), &mut pending);
        let mut read = BTreeMap::new();
        while let Some(expr) = pending.pop() {
            // What is called could assign any of them. An arrow function made
            // here could do so later, from a copy of what was read.
            if calls_something(expr) || matches!(expr.kind, ExprKind::Arrow(_)) {
                return BTreeMap::new();
            }
            if let ExprKind::Global(name) = &expr.kind
                && self.ready_early.contains(name)
                // An outer loop may have read it already.
                && !self.once.contains(name)
            {
                read.insert(name.clone(), expr.ty.clone());
            }
            pending.extend(children(expr));
        }
        for inner in every_statement(statement) {
            if let StmtKind::AssignGlobal { name, .. } = &inner.kind {
                read.remove(name);
            }
        }
        read
    }
}
