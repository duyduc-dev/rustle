//! Finds the two places where generated code could overflow the stack:
//! functions that call themselves, and types whose objects can form long chains.

use std::collections::{HashMap, HashSet};

use tsrs_checker::typed::{
    AssignOp, BinaryOp, Expr, ExprKind, Param, Program, Stmt, StmtKind, Type,
};

use crate::children;
use crate::closures::arrow_key;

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
    for function in &program.functions {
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
struct Unit<'a> {
    key: String,
    params: &'a [Param],
    return_type: &'a Type,
    body: &'a [Stmt],
}

/// The node standing for "some function of this type".
fn any_of(ty: &Type) -> String {
    format!("any {ty:?}")
}

/// Records what one function can call.
fn scan<'a>(unit: &Unit<'a>, calls: &mut Graph, units: &mut Vec<Unit<'a>>) {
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

/// Might this function keep values in memory while it runs? Strings, arrays and
/// objects do, and so do the helpers behind division and `toI32`.
fn uses_memory(unit: &Unit) -> bool {
    let plain = |ty: &Type| matches!(ty, Type::Number | Type::I32 | Type::Boolean | Type::Void);
    if !plain(unit.return_type) || unit.params.iter().any(|p| !plain(&p.ty)) {
        return true;
    }
    let mut pending = Vec::new();
    let divides = expressions(unit.body, &mut pending);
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
                ..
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
            StmtKind::Switch { subject, cases, .. } => {
                found.push(subject);
                for case in cases {
                    divides |= expressions(&case.body, found);
                }
            }
            StmtKind::Return(value) => found.extend(value),
            StmtKind::Break | StmtKind::Continue => {}
        }
    }
    divides
}

/// The object types through which a function can be reached.
pub(crate) fn types_holding_functions(program: &Program) -> HashSet<String> {
    let mut holding = HashSet::new();
    // Each round may find types that lead to the ones found before.
    loop {
        let found = holding.len();
        for declaration in &program.types {
            let fields = &declaration.fields;
            if fields
                .iter()
                .any(|field| holds_functions(&field.ty, &holding))
            {
                holding.insert(declaration.name.clone());
            }
        }
        if holding.len() == found {
            return holding;
        }
    }
}

/// Can a value of this type lead to a function value?
pub(crate) fn holds_functions(ty: &Type, holding: &HashSet<String>) -> bool {
    match ty {
        Type::Function { .. } => true,
        Type::Object(name) => holding.contains(name),
        Type::Tagged(names) => names.iter().any(|name| holding.contains(name)),
        Type::Array(inner) | Type::Nullable(inner) => holds_functions(inner, holding),
        _ => false,
    }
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
                .flat_map(|field| objects_inside(&field.ty))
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
    /// Only a nullable, array or union field can: any other would have to hold an
    /// object that existed first. A union may have a member that ends the chain.
    pub(crate) fn continues_chain(&self, owner: &str, field: &Type) -> bool {
        if !matches!(field, Type::Nullable(_) | Type::Array(_) | Type::Tagged(_)) {
            return false;
        }
        objects_inside(field)
            .into_iter()
            .any(|held| held == owner || reaches(&self.mentions, held, owner))
    }
}

/// The object types a type holds, however deeply.
fn objects_inside(ty: &Type) -> Vec<&str> {
    match ty {
        Type::Object(name) => vec![name],
        Type::Tagged(names) => names.iter().map(String::as_str).collect(),
        Type::Array(inner) | Type::Nullable(inner) => objects_inside(inner),
        _ => Vec::new(),
    }
}
