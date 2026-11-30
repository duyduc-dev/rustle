//! The type checker.
//!
//! Goal: whatever it accepts, `rustc` accepts too. A `rustc` error in generated
//! code is a bug in tsrs.
//!
//! Errors are collected rather than returned at once, so one run reports them
//! all. A check that fails records an error and returns `None`. Whoever uses
//! that result gives up quietly (with `?`), so one mistake is reported once.

mod closures;
mod dom;
mod expressions;
mod narrow;
mod objects;
mod switch;
pub mod typed;

use std::collections::{HashMap, HashSet};

use tsrs_frontend::Diagnostic;
use tsrs_frontend::ast::{self, BindingId, ExprKind, Pos, StmtKind, Type};

/// What an assignment writes to.
enum Place {
    Variable(String),
    Element,
    Field(String),
}

/// What a call to a function must look like.
#[derive(Clone)]
pub(crate) struct Signature {
    params: Vec<Type>,
    return_type: Type,
}

struct Checker {
    file: String,
    signatures: HashMap<String, Signature>,
    types: HashMap<String, objects::TypeInfo>,
    errors: Vec<Diagnostic>,
    // The fields below describe the function being checked.
    function_name: String,
    return_type: Type,
    variables: HashMap<BindingId, Type>,
    reassigned: HashSet<BindingId>,
    /// Set inside the methods and constructor of a class.
    class: Option<String>,
    /// Set while checking a constructor.
    constructor: Option<objects::Construction>,
    /// What is known about variables at this point.
    narrowed: narrow::Narrowed,
    /// The `switch` statements found to always match a case.
    exhaustive: HashSet<usize>,
    /// For each other `switch`, the `kind`s it has no `case` for.
    unmatched: HashMap<usize, Vec<String>>,
    /// Variables kept in a shared cell: captured by a closure and assigned.
    shared: HashSet<BindingId>,
    /// Variables a closure assigns, which can therefore never be narrowed.
    assigned_by_closures: HashSet<BindingId>,
}

/// Checks a whole file. On failure, returns every type error, in source order.
pub fn check(program: &ast::Program) -> Result<typed::Program, Vec<Diagnostic>> {
    let signatures = program
        .functions
        .iter()
        .map(|function| {
            let signature = Signature {
                params: function
                    .params
                    .iter()
                    .map(|param| param.ty.clone())
                    .collect(),
                return_type: function.return_type.clone(),
            };
            (function.name.clone(), signature)
        })
        .collect();
    let mut checker = Checker {
        file: program.file_name.clone(),
        signatures,
        types: objects::type_infos(&program.types),
        errors: Vec::new(),
        function_name: String::new(),
        return_type: Type::Void,
        variables: HashMap::new(),
        reassigned: HashSet::new(),
        class: None,
        constructor: None,
        narrowed: narrow::Narrowed::new(),
        exhaustive: HashSet::new(),
        unmatched: HashMap::new(),
        shared: HashSet::new(),
        assigned_by_closures: HashSet::new(),
    };

    let types = program
        .types
        .iter()
        .map(|declaration| checker.type_declaration(declaration))
        .collect();
    let functions = program
        .functions
        .iter()
        .map(|function| checker.function(function))
        .collect();

    if checker.errors.is_empty() {
        Ok(typed::Program {
            file_name: program.file_name.clone(),
            union_names: program.union_names.clone(),
            types,
            functions,
            uses_dom: program.uses_dom,
        })
    } else {
        checker
            .errors
            .sort_by_key(|error| (error.line, error.column));
        Err(checker.errors)
    }
}

impl Checker {
    /// Records an error. Returns `None` so callers can write
    /// `return self.fail(...)`.
    fn fail<T>(&mut self, pos: Pos, message: impl Into<String>) -> Option<T> {
        self.errors.push(Diagnostic::new(&self.file, pos, message));
        None
    }

    fn fail_with_help<T>(
        &mut self,
        pos: Pos,
        message: impl Into<String>,
        help: impl Into<String>,
    ) -> Option<T> {
        self.errors
            .push(Diagnostic::new(&self.file, pos, message).with_help(help));
        None
    }

    /// Resets what is known about variables, for a new function body.
    fn enter(&mut self, function: &ast::Function) {
        self.function_name = format!("function `{}`", function.name);
        self.return_type = function.return_type.clone();
        self.reassigned = function.reassigned.clone();
        self.shared = &function.captured & &function.reassigned;
        self.assigned_by_closures = function.assigned_by_closures.clone();
        self.narrowed.clear();
        self.variables = function
            .params
            .iter()
            .map(|param| (param.id, param.ty.clone()))
            .collect();
    }

    fn function(&mut self, function: &ast::Function) -> typed::Function {
        self.enter(function);

        let mut types = function.params.iter().map(|param| &param.ty);
        let shared = |ty: &Type| {
            matches!(
                ty,
                Type::Array(_)
                    | Type::Object(_)
                    | Type::Nullable(_)
                    | Type::Union(_)
                    | Type::Tagged(_)
                    | Type::Function { .. }
                    | Type::Element
                    | Type::Input
                    | Type::KeyboardEvent
            )
        };
        if function.exported && (types.any(shared) || shared(&function.return_type)) {
            self.fail_with_help::<()>(
                function.pos,
                format!(
                    "exported function `{}` cannot take or return an array, an object, a \
                     function, a union or `null`",
                    function.name
                ),
                "exports pass numbers, booleans and strings only: remove `export`",
            );
        }

        let body = self.block(&function.body);

        if function.return_type != Type::Void
            && !always_returns_in(&self.exhaustive, &function.body)
        {
            let help = self.missing_return_help(&function.body);
            self.fail_with_help::<()>(
                function.pos,
                format!(
                    "function `{}` does not return a value on every path",
                    function.name
                ),
                help,
            );
        }

        typed::Function {
            name: function.name.clone(),
            exported: function.exported,
            params: self.params(&function.params),
            return_type: function.return_type.clone(),
            body,
            line: function.pos.line,
        }
    }

    /// How to give a function a value on every path.
    fn missing_return_help(&self, body: &[ast::Stmt]) -> String {
        let plain = "add a `return` at the end of the function".to_string();
        let Some(StmtKind::Switch { id, .. }) = body.last().map(|last| &last.kind) else {
            return plain;
        };
        match self.unmatched.get(id) {
            Some(tags) => format!(
                "the `switch` has no `case` for {}: add it, or a `return` after the `switch`",
                tags.join(" or ")
            ),
            None => plain,
        }
    }

    fn params(&self, params: &[ast::Param]) -> Vec<typed::Param> {
        params
            .iter()
            .map(|param| {
                let shared = self.shared.contains(&param.id);
                typed::Param {
                    name: param.name.clone(),
                    ty: param.ty.clone(),
                    mutable: self.reassigned.contains(&param.id) && !shared,
                    shared,
                }
            })
            .collect()
    }

    /// Checks every statement. Failed ones are dropped, which is fine because
    /// the result is thrown away when there is any error.
    fn block(&mut self, statements: &[ast::Stmt]) -> Vec<typed::Stmt> {
        statements
            .iter()
            .filter_map(|statement| self.statement(statement))
            .collect()
    }

    fn statement(&mut self, statement: &ast::Stmt) -> Option<typed::Stmt> {
        let pos = statement.pos;
        let kind = match &statement.kind {
            StmtKind::Let {
                id,
                name,
                ty,
                value,
            } => {
                // Recorded first, so later uses are checked even if this fails.
                self.variables.insert(*id, ty.clone());
                let checked = self.expect(value, ty);
                self.note_assigned(*id, value, checked.as_ref());
                typed::StmtKind::Let {
                    name: name.clone(),
                    ty: ty.clone(),
                    mutable: self.reassigned.contains(id) && !self.shared.contains(id),
                    shared: self.shared.contains(id),
                    value: checked?,
                }
            }
            StmtKind::Assign {
                id,
                name,
                op,
                value,
            } => self.variable_assignment(pos, *id, name, *op, value)?,
            StmtKind::AssignElement {
                object,
                index,
                op,
                value,
            } => self.element_assignment(pos, object, index, *op, value)?,
            StmtKind::AssignField {
                object,
                field,
                op,
                value,
            } => self.field_assignment(pos, object, field, *op, value)?,
            StmtKind::ForOf {
                id,
                name,
                iterable,
                body,
            } => {
                let iterable_pos = iterable.pos;
                let iterable_ast = iterable;
                let iterable = self.iterable(iterable)?;
                if matches!(iterable.ty, Type::Nullable(_)) {
                    return self.may_be_null(iterable_ast, &iterable.ty);
                }
                let Type::Array(element) = &iterable.ty else {
                    let found = type_name(&iterable.ty);
                    return self.fail(
                        iterable_pos,
                        format!("`for ... of` works on arrays, found `{found}`"),
                    );
                };
                self.variables.insert(*id, (**element).clone());
                let mut in_loop = HashSet::new();
                narrow::assigned(body, &mut in_loop);
                let entry = narrow::without(&self.narrowed, &in_loop);
                self.narrowed = entry.clone();
                let checked_body = self.block(body);
                self.narrowed = entry;
                typed::StmtKind::ForOf {
                    name: name.clone(),
                    mutable: self.reassigned.contains(id) && !self.shared.contains(id),
                    shared: self.shared.contains(id),
                    iterable,
                    body: checked_body,
                }
            }
            StmtKind::Call(call) => typed::StmtKind::Call(self.call_statement(call)?),
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => {
                // Check all three parts before giving up on any of them.
                let facts = self.facts(condition);
                let condition = self.condition(condition);
                let before = self.narrowed.clone();

                self.narrowed = narrow::both(&before, &facts.when_true);
                let checked_then = self.block(then_body);
                let after_then = std::mem::take(&mut self.narrowed);

                self.narrowed = narrow::both(&before, &facts.when_false);
                let checked_else = else_body.as_ref().map(|body| self.block(body));
                let after_else = std::mem::take(&mut self.narrowed);

                // What follows is reached only from the branches that do not
                // jump away.
                let jumps = |body: &[ast::Stmt]| narrow::jumps_away(&self.exhaustive, body);
                let else_jumps = else_body.as_deref().is_some_and(jumps);
                self.narrowed = match (jumps(then_body), else_jumps) {
                    (true, _) => after_else,
                    (false, true) => after_then,
                    (false, false) => narrow::either(&after_then, &after_else),
                };
                typed::StmtKind::If {
                    condition: condition?,
                    then_body: checked_then,
                    else_body: checked_else,
                }
            }
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
            } => {
                // The loop body may run again after any of its assignments.
                let mut in_body = HashSet::new();
                narrow::assigned(body, &mut in_body);

                // A loop variable that only the update changes stays the same for
                // as long as the closures of one round can see it, so they can
                // simply copy it.
                for statement in init {
                    if let ast::StmtKind::Let { id, .. } = &statement.kind
                        && !in_body.contains(id)
                        && !self.assigned_by_closures.contains(id)
                    {
                        self.shared.remove(id);
                    }
                }

                let mut init = self.block(init);
                // A shared loop variable is replaced by a new cell each time
                // around, so it must be `mut`.
                let mut rebind = Vec::new();
                for statement in &mut init {
                    if let typed::StmtKind::Let {
                        name,
                        shared: true,
                        mutable,
                        ..
                    } = &mut statement.kind
                    {
                        *mutable = true;
                        rebind.push(name.clone());
                    }
                }

                let mut in_loop = in_body.clone();
                if let Some(update) = update {
                    narrow::assigned(std::slice::from_ref(&**update), &mut in_loop);
                }
                let entry = narrow::without(&self.narrowed, &in_loop);

                self.narrowed = entry.clone();
                let facts = condition.as_ref().map(|c| self.facts(c));
                let checked_condition = condition.as_ref().map(|c| self.condition(c));
                let (holds, fails) = match facts {
                    Some(facts) => (facts.when_true, facts.when_false),
                    None => Default::default(),
                };

                self.narrowed = narrow::both(&entry, &holds);
                let checked_body = self.block(body);

                // The update follows the body, which may have undone the facts.
                let still_holds = narrow::without(&holds, &in_body);
                self.narrowed = narrow::both(&entry, &still_holds);
                let checked_update = update.as_ref().map(|u| self.statement(u));

                // Without a `break`, the loop ends only when the condition fails.
                self.narrowed = if has_break(body) {
                    entry
                } else {
                    narrow::both(&entry, &fails)
                };
                typed::StmtKind::Loop {
                    rebind,
                    init,
                    condition: match checked_condition {
                        Some(checked) => Some(checked?),
                        None => None,
                    },
                    update: match checked_update {
                        Some(checked) => Some(Box::new(checked?)),
                        None => None,
                    },
                    body: checked_body,
                }
            }
            StmtKind::Block(body) => typed::StmtKind::Block(self.block(body)),
            StmtKind::Switch { id, subject, cases } => self.switch(pos, *id, subject, cases)?,
            StmtKind::Break => typed::StmtKind::Break,
            StmtKind::Continue => typed::StmtKind::Continue,
            StmtKind::Return(_) if self.constructor.is_some() => {
                return self.fail(pos, "`return` is not supported in a constructor");
            }
            StmtKind::Return(value) => {
                typed::StmtKind::Return(self.returned_value(pos, value.as_ref())?)
            }
        };
        Some(typed::Stmt {
            line: pos.line,
            kind,
        })
    }

    fn variable_assignment(
        &mut self,
        pos: Pos,
        id: BindingId,
        name: &str,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let target = self.variables[&id].clone();
        let place = Place::Variable(name.to_string());
        if !narrow::can_narrow(&target) {
            return Some(typed::StmtKind::Assign {
                name: name.to_string(),
                shared: self.shared.contains(&id),
                op,
                value: self.assigned_value(pos, &target, &place, op, value)?,
            });
        }
        if op == ast::AssignOp::Set {
            let checked = self.expect(value, &target);
            self.note_assigned(id, value, checked.as_ref());
            return Some(typed::StmtKind::Assign {
                name: name.to_string(),
                shared: self.shared.contains(&id),
                op,
                value: checked?,
            });
        }
        // `x += v` works on what `x` is known to hold, and is `x = x + v`.
        let current = self.read(id, name);
        let held = current.ty.clone();
        let by_closure = self.assigned_by_closures.contains(&id);
        if matches!(held, Type::Nullable(_)) {
            let help = if by_closure {
                format!("an arrow function assigns `{name}`, so a check cannot narrow it")
            } else {
                format!("check it first: `if ({name} !== null) {{ ... }}`")
            };
            return self.fail_with_help(pos, format!("`{name}` may be `null`"), help);
        }
        if matches!(held, Type::Union(_) | Type::Tagged(_)) {
            let message = format!("`{name}` is a `{}` here", type_name(&held));
            let help = if by_closure {
                format!("an arrow function assigns `{name}`, so a check cannot narrow it")
            } else if matches!(held, Type::Union(_)) {
                "check what it holds first, with `typeof`".to_string()
            } else {
                "check which it is first, with its `kind`".to_string()
            };
            return self.fail_with_help(pos, message, help);
        }
        let added = self.assigned_value(pos, &held, &place, op, value)?;
        Some(typed::StmtKind::Assign {
            name: name.to_string(),
            shared: self.shared.contains(&id),
            op: ast::AssignOp::Set,
            value: expressions::updated(current, &target, op, added),
        })
    }

    /// The right-hand side of `=`, `+=`, `++` and friends, stored in a place of
    /// type `target`.
    fn assigned_value(
        &mut self,
        pos: Pos,
        target: &Type,
        place: &Place,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::Expr> {
        if op == ast::AssignOp::Set {
            return self.expect(value, target);
        }
        let kind = type_name(target);
        // How error messages refer to the thing assigned to.
        let subject = match place {
            Place::Variable(name) => format!("`{name}` is a `{kind}`, so it"),
            Place::Element => format!("a `{kind}` element"),
            Place::Field(name) => format!("field `{name}` is a `{kind}`, so it"),
        };
        match target {
            Type::String if op == ast::AssignOp::Add => {
                // As with `+`, numbers and booleans are turned into text.
                self.text(value)
            }
            Type::String => self.fail(
                pos,
                format!("{subject} can only be assigned with `=` or `+=`"),
            ),
            Type::I32 if op == ast::AssignOp::Divide => {
                let (stored_in, help) = match place {
                    Place::Variable(name) => (
                        format!("the `i32` variable `{name}`"),
                        format!("write `{name} = toI32({name} / ...)`"),
                    ),
                    Place::Element => (
                        "an `i32` element".to_string(),
                        "assign `toI32(...)` of the division with `=`".to_string(),
                    ),
                    Place::Field(name) => (
                        format!("the `i32` field `{name}`"),
                        "assign `toI32(...)` of the division with `=`".to_string(),
                    ),
                };
                self.fail_with_help(
                    pos,
                    format!("`/=` produces a `number`, which cannot be stored in {stored_in}"),
                    help,
                )
            }
            Type::Number | Type::I32 => self.expect(value, target),
            _ => self.fail(pos, format!("{subject} can only be assigned with `=`")),
        }
    }

    fn element_assignment(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        index: &ast::Expr,
        op: ast::AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let object_ast = object;
        let object = self.value(object, None);
        let index = self.index_value(index);
        if let Some(checked) = &object
            && matches!(checked.ty, Type::Nullable(_))
        {
            return self.may_be_null(object_ast, &checked.ty);
        }
        let element = match object.as_ref().map(|object| &object.ty) {
            Some(Type::Array(element)) => (**element).clone(),
            Some(Type::String) => return self.fail(pos, "strings cannot be changed"),
            Some(other) => {
                let found = type_name(other);
                return self.fail(pos, format!("`{found}` cannot be indexed"));
            }
            None => return None,
        };
        let value = self.assigned_value(pos, &element, &Place::Element, op, value);
        Some(typed::StmtKind::AssignElement {
            object: object?,
            index: index?,
            op,
            value: value?,
        })
    }

    /// `Option<Option<..>>`: the outer `None` means an error was reported, the
    /// inner one is a plain `return;`.
    fn returned_value(
        &mut self,
        pos: Pos,
        value: Option<&ast::Expr>,
    ) -> Option<Option<typed::Expr>> {
        let expected = self.return_type.clone();
        match value {
            None if expected == Type::Void => Some(None),
            None => self.fail(
                pos,
                format!("`return` needs a value of type `{}`", type_name(&expected)),
            ),
            Some(value) if expected == Type::Void => {
                // `return log();` is fine when `log` returns nothing either.
                if let ExprKind::Call { .. }
                | ExprKind::MethodCall { .. }
                | ExprKind::Apply { .. }
                | ExprKind::Document { .. } = value.kind
                {
                    let call = self.call_statement(value)?;
                    if call.ty == Type::Void {
                        return Some(Some(call));
                    }
                }
                let message = format!(
                    "{} returns `void`, so `return` cannot have a value",
                    self.function_name
                );
                self.fail(value.pos, message)
            }
            Some(value) => Some(Some(self.expect(value, &expected)?)),
        }
    }
}

/// Does every path through these statements end in `return` (or never end)?
///
/// This must not be more generous than `rustc`, or accepted code would fail to
/// compile.
fn always_returns_in(exhaustive: &HashSet<usize>, statements: &[ast::Stmt]) -> bool {
    let returns = |body: &[ast::Stmt]| always_returns_in(exhaustive, body);
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Return(_) => true,
        StmtKind::Block(body) => returns(body),
        StmtKind::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => returns(then_body) && returns(else_body),
        StmtKind::Loop {
            condition, body, ..
        } => is_endless(condition.as_ref()) && !has_break(body),
        StmtKind::Switch { id, cases, .. } => switch::switch_returns(exhaustive, *id, cases),
        _ => false,
    })
}

/// `while (true)` and `for (;;)` only end through `break` or `return`.
fn is_endless(condition: Option<&ast::Expr>) -> bool {
    condition.is_none_or(|c| matches!(c.kind, ExprKind::Boolean(true)))
}

/// Is there a `break` that leaves the loop owning these statements?
fn has_break(statements: &[ast::Stmt]) -> bool {
    statements.iter().any(|statement| match &statement.kind {
        StmtKind::Break => true,
        StmtKind::Block(body) => has_break(body),
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => has_break(then_body) || else_body.as_deref().is_some_and(has_break),
        // A `break` in a nested loop leaves that loop.
        _ => false,
    })
}

/// How a type is written in source.
pub fn type_name(ty: &Type) -> String {
    let name = match ty {
        Type::Array(element) => {
            let element_name = type_name(element);
            return match **element {
                Type::Nullable(_) | Type::Union(_) | Type::Tagged(_) | Type::Function { .. } => {
                    format!("({element_name})[]")
                }
                _ => format!("{element_name}[]"),
            };
        }
        Type::Nullable(inner) => {
            let inner_name = type_name(inner);
            return match **inner {
                Type::Function { .. } => format!("({inner_name}) | null"),
                _ => format!("{inner_name} | null"),
            };
        }
        Type::Union(members) => {
            let members: Vec<String> = members.iter().map(type_name).collect();
            return members.join(" | ");
        }
        Type::Tagged(names) => return names.join(" | "),
        Type::Function { params, returns } => {
            let params: Vec<String> = params.iter().map(type_name).collect();
            return format!("({}) => {}", params.join(", "), type_name(returns));
        }
        Type::Object(name) => return name.clone(),
        Type::Number => "number",
        Type::I32 => "i32",
        Type::Boolean => "boolean",
        Type::String => "string",
        Type::Void => "void",
        Type::Element => "HTMLElement",
        Type::Input => "HTMLInputElement",
        Type::KeyboardEvent => "KeyboardEvent",
    };
    name.to_string()
}
