//! Writes one statement.

use crate::expressions::is_nonzero_literal;
use crate::generator::Generator;
use crate::generator::LoopLabels;
use crate::names::rust_name;
use crate::statements::appended;
use crate::statements::continues_in_switch;
use tsrs_checker::typed::{AssignOp, Expr, ExprKind, Stmt, StmtKind, Type};

impl Generator {
    pub(crate) fn statement(&mut self, statement: &Stmt) {
        self.source_comment(statement.line);
        self.mark(statement.line);
        match &statement.kind {
            StmtKind::Let {
                name,
                ty,
                mutable,
                shared,
                value,
            } => {
                let mutable = if *mutable { "mut " } else { "" };
                let mut value = self.expression(value);
                let ty = if *shared {
                    let (ty, cell) = self.cell(ty);
                    value = format!("Rc::new({cell}::new({value}))");
                    ty
                } else {
                    self.type_text(ty)
                };
                self.line(&format!(
                    "let {mutable}{}: {ty} = {value};",
                    rust_name(name)
                ));
            }
            StmtKind::Assign {
                name,
                shared: true,
                op,
                value,
            } => self.shared_assignment(name, *op, value),
            StmtKind::Assign {
                name, op, value, ..
            } => {
                if value.ty == Type::String
                    && let Some(added) = appended(name, *op, value)
                {
                    let added = self.joined(added);
                    self.line(&format!("{}.append({added});", rust_name(name)));
                    return;
                }
                if *op == AssignOp::Divide && !is_nonzero_literal(value) {
                    self.uses_div = true;
                    let name = rust_name(name);
                    let value = self.expression(value);
                    self.line(&format!("{name} = __div({name}, {value});"));
                    return;
                }
                if *op == AssignOp::Remainder && value.ty == Type::Number {
                    self.uses_rem = true;
                    let name = rust_name(name);
                    let value = self.expression(value);
                    self.line(&format!("{name} = __rem({name}, {value});"));
                    return;
                }
                let operator = match op {
                    AssignOp::Set => "=",
                    AssignOp::Add => "+=",
                    AssignOp::Subtract => "-=",
                    AssignOp::Multiply => "*=",
                    AssignOp::Divide => "/=",
                    AssignOp::Remainder => "%=",
                };
                let value = self.expression(value);
                self.line(&format!("{} {operator} {value};", rust_name(name)));
            }
            StmtKind::AssignElement {
                object,
                index,
                op,
                value,
            } => self.element_assignment(object, index, *op, value),
            StmtKind::AssignField {
                object,
                field,
                op,
                value,
            } => self.field_assignment(object, field, *op, value),
            StmtKind::Construct { class, fields } => {
                let object = self.object_value(class, fields);
                self.line(&format!("let this = {object};"));
            }
            StmtKind::ForOf {
                name,
                mutable,
                shared,
                iterable,
                body,
            } => {
                let mutable = if *mutable { "mut " } else { "" };
                let iterable_type = iterable.ty.clone();
                let iterable = self.borrowed(iterable);
                // Inside a `switch`, `continue` may have to name this loop.
                let label = continues_in_switch(body).then(|| {
                    self.loop_count += 1;
                    format!("'loop{}", self.loop_count)
                });
                let before = label
                    .as_ref()
                    .map_or(String::new(), |label| format!("{label}: "));
                self.line(&format!(
                    "{before}for {mutable}{} in {iterable}.iter() {{",
                    rust_name(name)
                ));
                // Otherwise `break` and `continue` mean the same as in the source.
                self.loops.push(LoopLabels {
                    on_break: None,
                    on_continue: label.map(|label| format!("continue {label};")),
                });
                if *shared {
                    // A new cell each time around.
                    let ty = match &iterable_type {
                        Type::Array(element) => (**element).clone(),
                        // Going through a string gives strings.
                        other => other.clone(),
                    };
                    let (ty, cell) = self.cell(&ty);
                    let name = rust_name(name);
                    self.depth += 1;
                    self.line(&format!("let {name}: {ty} = Rc::new({cell}::new({name}));"));
                    self.depth -= 1;
                }
                self.block(body);
                self.loops.pop();
                self.line("}");
            }
            StmtKind::Call(call) => {
                let call = match &call.kind {
                    // Popping an empty array is fine if the result is not used.
                    ExprKind::Pop(array) => format!("{}.remove_last()", self.borrowed(array)),
                    _ => self.expression(call),
                };
                if call.starts_with('{') {
                    // A statement starting with `{` would be read as a block.
                    self.line(&format!("let _ = {call};"));
                } else {
                    self.line(&format!("{call};"));
                }
            }
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => self.if_chain(condition, then_body, else_body.as_deref()),
            StmtKind::Loop {
                rebind,
                init,
                condition,
                update,
                body,
            } => self.loop_statement(
                statement.line,
                rebind,
                init,
                condition.as_ref(),
                update.as_deref(),
                body,
            ),
            StmtKind::Block(body) => {
                self.line("{");
                self.block(body);
                self.line("}");
            }
            StmtKind::Switch {
                subject,
                cases,
                exhaustive,
            } => self.switch(subject, cases, *exhaustive),
            StmtKind::Break => {
                let label = self.loops.last().and_then(|l| l.on_break.clone());
                match label {
                    Some(label) => self.line(&format!("break {label};")),
                    None => self.line("break;"),
                }
            }
            StmtKind::Continue => {
                let label = self.loops.last().and_then(|l| l.on_continue.clone());
                match label {
                    Some(statement) => self.line(&statement),
                    None => self.line("continue;"),
                }
            }
            StmtKind::Return(value) => match value {
                // The last line of a constructor hands over the new object.
                Some(Expr {
                    kind: ExprKind::This,
                    ..
                }) if self.in_constructor && !self.in_closure => self.line("return this;"),
                Some(value) => {
                    let value = self.expression(value);
                    self.line(&format!("return {value};"));
                }
                None => self.line("return;"),
            },
        }
    }
}
