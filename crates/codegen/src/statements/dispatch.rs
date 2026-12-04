//! Writes one statement, handing each kind to its own method.

use crate::generator::Generator;
use crate::names::global_name;
use crate::names::rust_name;
use crate::statements::Jump;
use crate::statements::LoopHeader;
use tsrs_checker::typed::{LoopVariable, Stmt, StmtKind};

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
            } => self.let_statement(name, ty, *mutable, *shared, value),
            StmtKind::LetCounter { name, value } => {
                let value = self.integer(value);
                self.line(&format!("let mut {}: i64 = {value};", rust_name(name)));
            }
            StmtKind::StepCounter { name, step } => {
                let sign = if *step < 0 { "-=" } else { "+=" };
                let step = step.unsigned_abs();
                self.line(&format!("{} {sign} {step};", rust_name(name)));
            }
            StmtKind::Assign {
                name,
                shared: true,
                op,
                value,
            } => self.shared_assignment(name, *op, value),
            StmtKind::Assign {
                name, op, value, ..
            } => self.variable_assignment(name, *op, value),
            StmtKind::AssignGlobal { name, value } => {
                let value = self.whole(value);
                self.line(&format!("{}.write({value});", global_name(name)));
            }
            StmtKind::AssignElement {
                object,
                index,
                op,
                value,
            } => self.element_assignment(object, index, *op, value),
            StmtKind::AssignTupleItem { object, at, value } => {
                let object = self.borrowed(object);
                let value = self.expression(value);
                self.line(&format!("{object}.set_{at}({value});"));
            }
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
                second,
                name,
                mutable,
                shared,
                iterable,
                body,
                label,
            } => {
                let first = LoopVariable {
                    name: name.clone(),
                    mutable: *mutable,
                    shared: *shared,
                };
                let once = self.read_once(statement);
                self.for_of(&first, second.as_ref(), iterable, body, label.as_deref());
                self.end_once(once);
            }
            StmtKind::Call(call) => self.call_statement(call),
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
                label,
            } => {
                let once = self.read_once(statement);
                let header = LoopHeader {
                    rebind,
                    init,
                    condition: condition.as_ref(),
                    update: update.as_deref(),
                    label: label.as_deref(),
                };
                self.loop_statement(statement.line, header, body);
                self.end_once(once);
            }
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
            StmtKind::Break => self.break_statement(),
            StmtKind::Continue => self.continue_statement(),
            StmtKind::BreakTo(label) => self.jump_to(label, Jump::Break),
            StmtKind::ContinueTo(label) => self.jump_to(label, Jump::Continue),
            StmtKind::Return(value) => self.return_statement(value.as_ref()),
            StmtKind::Stop { error, message } => self.throw_statement(error, message),
            StmtKind::Throw(error) => self.throw_error(error),
            StmtKind::Try {
                body,
                binding,
                handler,
            } => self.try_statement(body, binding.as_deref(), handler),
            StmtKind::Finally { body, finalizer } => self.finally_statement(body, finalizer),
        }
    }
}
