//! Recursive functions that need a stack check.

use crate::closures::arrow_key;
use crate::recursion::Graph;
use crate::recursion::expressions;
use crate::recursion::in_cycles;
use crate::recursion::reaches;
use crate::recursion::uses_memory;
use crate::walk::children;
use std::collections::HashSet;
use tsrs_checker::typed::{ExprKind, Param, Program, Stmt, Type};

/// Recursive functions that need a stack check. A function is named `f`, a method
/// `Class.method`, a constructor `Class.new` and an arrow function `arrow#1`.
///
/// Only recursion that keeps values on the stack inside the Wasm memory can leave
/// the module unusable. Recursion over plain numbers and booleans merely hits the
/// JS engine's limit, which does no harm, so it is spared the cost of a check.
///
/// A call of a function value could reach any function of that type that is used
/// as a value. The graph has a node per function type to say so.
pub(crate) fn functions_to_check(program: &Program) -> HashSet<String> {
    let mut pending = Vec::new();
    for function in program.initializer.iter().chain(&program.functions) {
        pending.push(Unit {
            key: function.name.clone(),
            params: &function.params,
            return_type: &function.return_type,
            body: &function.body,
        });
    }
    for declaration in &program.types {
        for function in declaration.constructor.iter().chain(&declaration.methods) {
            pending.push(Unit {
                key: format!("{}.{}", declaration.name, function.name),
                params: &function.params,
                return_type: &function.return_type,
                body: &function.body,
            });
        }
    }

    let mut calls = Graph::new();
    let mut using_memory = HashSet::new();
    // Looking at one function may find arrow functions, which join the queue.
    while let Some(unit) = pending.pop() {
        if uses_memory(&unit) {
            using_memory.insert(unit.key.clone());
        }
        scan(&unit, &mut calls, &mut pending);
    }
    in_cycles(&calls)
        .into_iter()
        // What it calls counts too: Rust may copy that code into this function.
        .filter(|name| {
            using_memory
                .iter()
                .any(|user| user == name || reaches(&calls, name, user))
        })
        .collect()
}

/// A function, method or arrow function.
pub(crate) struct Unit<'a> {
    pub(crate) key: String,
    pub(crate) params: &'a [Param],
    pub(crate) return_type: &'a Type,
    pub(crate) body: &'a [Stmt],
}

/// The node standing for "some function of this type".
pub(crate) fn any_of(ty: &Type) -> String {
    format!("any {ty:?}")
}

/// Records what one function can call.
pub(crate) fn scan<'a>(unit: &Unit<'a>, calls: &mut Graph, units: &mut Vec<Unit<'a>>) {
    calls.entry(unit.key.clone()).or_default();
    let mut edge = |from: &str, to: String| {
        calls.entry(from.to_string()).or_default().insert(to);
    };
    let mut pending = Vec::new();
    expressions(unit.body, &mut pending);
    while let Some(expr) = pending.pop() {
        match &expr.kind {
            ExprKind::Call { callee, .. } => edge(&unit.key, callee.clone()),
            ExprKind::New { class, .. } => edge(&unit.key, format!("{class}.new")),
            ExprKind::MethodCall { object, method, .. } => {
                if let Type::Object(class) = &object.ty {
                    edge(&unit.key, format!("{class}.{method}"));
                }
            }
            ExprKind::Apply { callee, .. } => edge(&unit.key, any_of(&callee.ty)),
            // Making a function value calls nothing, but a call of that type may
            // now end up here.
            ExprKind::FunctionRef(name) => edge(&any_of(&expr.ty), name.clone()),
            ExprKind::Arrow(arrow) => {
                edge(&any_of(&expr.ty), arrow_key(arrow));
                units.push(Unit {
                    key: arrow_key(arrow),
                    params: &arrow.params,
                    return_type: &arrow.return_type,
                    body: &arrow.body,
                });
            }
            ExprKind::ArrayCall {
                object,
                callback,
                initial,
                ..
            } => {
                pending.push(object);
                pending.extend(initial.as_deref());
                // The method calls the callback right here.
                match &callback.kind {
                    ExprKind::FunctionRef(name) => edge(&unit.key, name.clone()),
                    ExprKind::Arrow(arrow) => {
                        edge(&unit.key, arrow_key(arrow));
                        units.push(Unit {
                            key: arrow_key(arrow),
                            params: &arrow.params,
                            return_type: &arrow.return_type,
                            body: &arrow.body,
                        });
                    }
                    _ => {
                        edge(&unit.key, any_of(&callback.ty));
                        pending.push(callback);
                    }
                }
                continue;
            }
            _ => {}
        }
        pending.extend(children(expr));
    }
}
