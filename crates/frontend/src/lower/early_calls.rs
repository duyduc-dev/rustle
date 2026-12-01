//! A `const` function that an initial value written before it might reach,
//! through some other function. JavaScript throws a `ReferenceError` there, so
//! the program notes when the declaration has run, and the function asks first.

use crate::ast::{
    Annotation, AssignOp, Expr, ExprKind, Function, Global, Pos, Stmt, StmtKind, Type, UnaryOp,
};
use crate::lower::Lowerer;

/// Where the initial values are, each place being a file and where a declarator
/// starts in it.
#[derive(Default)]
pub(crate) struct Initials {
    /// The place of each statement of the initializer.
    pub(crate) places: Vec<(usize, u32)>,
    /// The places of those that call something.
    pub(crate) calling: Vec<(usize, u32)>,
}

/// The variable that says whether `function` has been declared. Names starting
/// with `__` are free for tsrs.
fn flag(function: &str) -> String {
    format!("__declared_{function}")
}

impl Lowerer {
    /// Run once everything is lowered. Only a function that other code of the
    /// program uses can be reached early, and only by a value written before it.
    pub(crate) fn guard_early_calls(
        &mut self,
        initials: &Initials,
        initializer: &mut Option<Function>,
        globals: &mut Vec<Global>,
        functions: &mut [Function],
    ) {
        let Some(initializer) = initializer else {
            return;
        };
        let mut reachable: Vec<((usize, u32), &String)> = self
            .const_functions
            .iter()
            .filter(|(name, declared)| {
                let earlier =
                    |&(file, start): &(usize, u32)| file == declared.file && start < declared.end;
                self.used_by_others.contains(*name) && initials.calling.iter().any(earlier)
            })
            .map(|(name, declared)| ((declared.file, declared.end), name))
            .collect();
        // The last first, so that inserting one does not move the others.
        reachable.sort();
        reachable.reverse();
        let mut at_start = Vec::new();
        for (end, name) in reachable {
            let pos = initializer.pos;
            let after = initials.places.iter().filter(|&&place| place < end).count();
            initializer.body.insert(after, set(name, true, pos));
            at_start.push(set(name, false, pos));
            globals.push(Global {
                name: flag(name),
                ty: Annotation::Written(Type::Boolean),
            });
            if let Some(function) = functions.iter_mut().find(|f| f.name == *name) {
                guard(function, &self.const_functions[name].written);
            }
        }
        initializer.body.splice(0..0, at_start);
    }
}

/// Begins the function with `if (!declared) throw ...`.
fn guard(function: &mut Function, written: &str) {
    let pos = function.pos;
    let message = format!("`{written}` is used before its declaration");
    let expr = |kind| Expr { pos, kind };
    let throw = Stmt {
        pos,
        kind: StmtKind::Throw {
            error: "Error",
            message: Box::new(expr(ExprKind::String(message.encode_utf16().collect()))),
        },
    };
    let condition = expr(ExprKind::Unary {
        op: UnaryOp::Not,
        operand: Box::new(expr(ExprKind::Global(flag(&function.name)))),
    });
    let check = StmtKind::If {
        condition,
        then_body: vec![throw],
        else_body: None,
    };
    function.body.insert(0, Stmt { pos, kind: check });
}

fn set(function: &str, declared: bool, pos: Pos) -> Stmt {
    Stmt {
        pos,
        kind: StmtKind::AssignGlobal {
            name: flag(function),
            op: AssignOp::Set,
            value: Expr {
                pos,
                kind: ExprKind::Boolean(declared),
            },
        },
    }
}
