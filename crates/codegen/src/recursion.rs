//! Finds the two places where generated code could overflow the stack:
//! functions that call themselves, and types whose objects can form long chains.

use std::collections::{HashMap, HashSet};

use tsrs_checker::typed::{
    AssignOp, BinaryOp, Expr, ExprKind, Function, Program, Stmt, StmtKind, Type,
};

use crate::children;

/// For each name, the names it leads to directly.
type Graph = HashMap<String, HashSet<String>>;

/// The nodes that can reach themselves.
fn in_cycles(graph: &Graph) -> HashSet<String> {
    graph
        .keys()
        .filter(|start| reaches(graph, start, start))
        .cloned()
        .collect()
}

/// Is there a path of at least one step from `from` to `to`?
fn reaches(graph: &Graph, from: &str, to: &str) -> bool {
    let mut seen = HashSet::new();
    let mut pending = vec![from];
    while let Some(node) = pending.pop() {
        for next in graph.get(node).into_iter().flatten() {
            if next == to {
                return true;
            }
            if seen.insert(next.as_str()) {
                pending.push(next);
            }
        }
    }
    false
}

/// Recursive functions that need a stack check. A function is named `f`, a method
/// `Class.method` and a constructor `Class.new`.
///
/// Only recursion that keeps values on the stack inside the Wasm memory can leave
/// the module unusable. Recursion over plain numbers and booleans merely hits the
/// JS engine's limit, which does no harm, so it is spared the cost of a check.
pub(crate) fn functions_to_check(program: &Program) -> HashSet<String> {
    let mut functions = Vec::new();
    for function in &program.functions {
        functions.push((function.name.clone(), function));
    }
    for declaration in &program.types {
        for function in declaration.constructor.iter().chain(&declaration.methods) {
            functions.push((format!("{}.{}", declaration.name, function.name), function));
        }
    }

    let mut calls = Graph::new();
    let mut using_memory = HashSet::new();
    for (name, function) in functions {
        calls.insert(name.clone(), callees(&function.body));
        if uses_memory(function) {
            using_memory.insert(name);
        }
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

/// Might this function keep values in memory while it runs? Strings, arrays and
/// objects do, and so do the helpers behind division and `toI32`.
fn uses_memory(function: &Function) -> bool {
    let plain = |ty: &Type| matches!(ty, Type::Number | Type::I32 | Type::Boolean | Type::Void);
    if !plain(&function.return_type) || function.params.iter().any(|p| !plain(&p.ty)) {
        return true;
    }
    let mut pending = Vec::new();
    let divides = expressions(&function.body, &mut pending);
    while let Some(expr) = pending.pop() {
        let helper = matches!(
            expr.kind,
            ExprKind::ToI32(_)
                | ExprKind::Binary {
                    op: BinaryOp::Divide,
                    ..
                }
        );
        if helper || !plain(&expr.ty) {
            return true;
        }
        pending.extend(children(expr));
    }
    divides
}

fn callees(body: &[Stmt]) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut pending = Vec::new();
    expressions(body, &mut pending);
    while let Some(expr) = pending.pop() {
        match &expr.kind {
            ExprKind::Call { callee, .. } => {
                found.insert(callee.clone());
            }
            ExprKind::New { class, .. } => {
                found.insert(format!("{class}.new"));
            }
            ExprKind::MethodCall { object, method, .. } => {
                if let Type::Object(class) = &object.ty {
                    found.insert(format!("{class}.{method}"));
                }
            }
            _ => {}
        }
        pending.extend(children(expr));
    }
    found
}

/// Collects the expressions that statements contain directly. Returns whether
/// any of the statements is a `/=`.
// `'a` is a lifetime: the collected references live as long as the statements.
fn expressions<'a>(statements: &'a [Stmt], found: &mut Vec<&'a Expr>) -> bool {
    let mut divides = false;
    for statement in statements {
        match &statement.kind {
            StmtKind::Let { value, .. } => found.push(value),
            StmtKind::Assign { op, value, .. } => {
                divides |= *op == AssignOp::Divide;
                found.push(value);
            }
            StmtKind::AssignElement {
                object,
                index,
                value,
                ..
            } => found.extend([object, index, value]),
            StmtKind::AssignField { object, value, .. } => found.extend([object, value]),
            StmtKind::Construct { fields, .. } => {
                found.extend(fields.iter().map(|(_, value)| value));
            }
            StmtKind::Call(call) => found.push(call),
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => {
                found.push(condition);
                divides |= expressions(then_body, found);
                if let Some(else_body) = else_body {
                    divides |= expressions(else_body, found);
                }
            }
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
            } => {
                divides |= expressions(init, found);
                found.extend(condition);
                if let Some(update) = update {
                    divides |= expressions(std::slice::from_ref(&**update), found);
                }
                divides |= expressions(body, found);
            }
            StmtKind::ForOf { iterable, body, .. } => {
                found.push(iterable);
                divides |= expressions(body, found);
            }
            StmtKind::Block(body) => divides |= expressions(body, found),
            StmtKind::Return(value) => found.extend(value),
            StmtKind::Break | StmtKind::Continue => {}
        }
    }
    divides
}

/// Which types can refer to themselves through their fields.
pub(crate) struct CyclicTypes {
    /// For each type, the types its fields mention.
    mentions: Graph,
}

pub(crate) fn types_in_cycles(program: &Program) -> CyclicTypes {
    let mentions = program
        .types
        .iter()
        .map(|declaration| {
            let mentioned = declaration
                .fields
                .iter()
                .filter_map(|field| object_inside(&field.ty))
                .map(str::to_string)
                .collect();
            (declaration.name.clone(), mentioned)
        })
        .collect();
    CyclicTypes { mentions }
}

impl CyclicTypes {
    /// Is the field a plain link to the next object of the same type?
    pub(crate) fn is_self_link(owner: &str, field: &Type) -> bool {
        matches!(field, Type::Nullable(held) if matches!(&**held, Type::Object(name) if name == owner))
    }

    /// Can this field of `owner` hold more objects that lead back to `owner`?
    /// Only a nullable or array field can: any other would have to hold an
    /// object that existed first.
    pub(crate) fn continues_chain(&self, owner: &str, field: &Type) -> bool {
        if !matches!(field, Type::Nullable(_) | Type::Array(_)) {
            return false;
        }
        object_inside(field)
            .is_some_and(|held| held == owner || reaches(&self.mentions, held, owner))
    }
}

/// The object type a type holds, however deeply.
fn object_inside(ty: &Type) -> Option<&str> {
    match ty {
        Type::Object(name) => Some(name),
        Type::Array(inner) | Type::Nullable(inner) => object_inside(inner),
        _ => None,
    }
}
