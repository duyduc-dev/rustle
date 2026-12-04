//! Which functions can pass an error on to the one that called them.
//!
//! Such a function returns a `Result` in Rust: `Ok(value)` for the value, `Err(error)`
//! for a thrown error. In TypeScript the error simply flies up the calls, until a
//! `catch`. A function passes an error on if it throws outside of any `try` body,
//! or calls one that does, and it does so in the same way for an error thrown
//! inside a `catch`.

use crate::recursion::expressions;
use crate::walk::children;
use std::collections::HashSet;
use tsrs_checker::typed::{Expr, ExprKind, Program, Stmt, StmtKind, Type};

/// The key of a method in the set of throwers: `Class.method`. A plain function
/// is kept under its own name.
pub(crate) fn method_key(owner: &str, method: &str) -> String {
    format!("{owner}.{method}")
}

pub(crate) fn throwers(program: &Program) -> HashSet<String> {
    let methods = program.types.iter().flat_map(|declaration| {
        // A constructor is kept as `Class.new`.
        declaration
            .constructor
            .iter()
            .chain(&declaration.methods)
            .map(|method| (method_key(&declaration.name, &method.name), &method.body))
    });
    let functions = program
        .functions
        .iter()
        .map(|function| (function.name.clone(), &function.body));
    let all: Vec<(String, &Vec<Stmt>)> = functions.chain(methods).collect();
    let mut found = HashSet::new();
    // A function that calls a thrower is one too, so go on until nothing is added.
    loop {
        let before = found.len();
        for (key, body) in &all {
            if !found.contains(key) && escapes(body, &found) {
                found.insert(key.clone());
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// Can an error leave these statements?
fn escapes(statements: &[Stmt], throwers: &HashSet<String>) -> bool {
    let calls = |expr: Option<&Expr>| expr.is_some_and(|expr| calls_thrower(expr, throwers));
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Throw(_) => true,
        // An error of the body is caught here.
        StmtKind::Try { handler, .. } => escapes(handler, throwers),
        // An error that the body does not catch goes on after the `finally`.
        StmtKind::Finally { body, finalizer } => {
            escapes(body, throwers) || escapes(finalizer, throwers)
        }
        StmtKind::If {
            condition,
            then_body,
            else_body,
        } => {
            calls(Some(condition))
                || escapes(then_body, throwers)
                || else_body
                    .as_deref()
                    .is_some_and(|body| escapes(body, throwers))
        }
        StmtKind::Loop {
            init,
            condition,
            update,
            body,
            ..
        } => {
            escapes(init, throwers)
                || calls(condition.as_ref())
                || update
                    .as_deref()
                    .is_some_and(|update| escapes(std::slice::from_ref(update), throwers))
                || escapes(body, throwers)
        }
        StmtKind::ForOf { iterable, body, .. } => calls(Some(iterable)) || escapes(body, throwers),
        StmtKind::Block(body) => escapes(body, throwers),
        StmtKind::Switch { subject, cases, .. } => {
            calls(Some(subject)) || cases.iter().any(|case| escapes(&case.body, throwers))
        }
        // The others hold no statements.
        _ => {
            let mut found = Vec::new();
            expressions(std::slice::from_ref(statement), &mut found);
            found.into_iter().any(|expr| calls_thrower(expr, throwers))
        }
    })
}

/// Does evaluating this expression call a function that passes errors on?
fn calls_thrower(expr: &Expr, throwers: &HashSet<String>) -> bool {
    let throws = match &expr.kind {
        ExprKind::Call { callee, .. } => throwers.contains(callee),
        // The text may not be JSON, or not be what was wanted.
        ExprKind::Console {
            method: tsrs_checker::typed::ConsoleMethod::Parse,
            ..
        } => true,
        // A malformed text is a `URIError`.
        ExprKind::NumberOp { func, .. } => func.may_throw(),
        ExprKind::New { class, .. } => throwers.contains(&method_key(class, "new")),
        ExprKind::MethodCall { object, method, .. } => {
            matches!(&object.ty, Type::Object(owner) if throwers.contains(&method_key(owner, method)))
        }
        _ => false,
    };
    throws
        || children(expr)
            .into_iter()
            .any(|child| calls_thrower(child, throwers))
}

/// Does this code never run to its end, so that what follows is not reached? This
/// must say so wherever the checker lets a function end in a `try`.
pub(crate) fn diverges(statements: &[Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_) | StmtKind::Stop { .. } | StmtKind::Throw(_) => true,
        StmtKind::Block(body) => diverges(body),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => diverges(then_body) && diverges(else_body),
        StmtKind::Try { body, handler, .. } => diverges(body) && diverges(handler),
        StmtKind::Finally { body, finalizer } => diverges(body) || diverges(finalizer),
        _ => false,
    })
}
