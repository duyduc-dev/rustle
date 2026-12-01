//! Assignment to shared variables and array elements.

use crate::expressions::binary_op;
use crate::expressions::combine;
use crate::expressions::element_at;
use crate::expressions::is_nonzero_literal;
use crate::expressions::variable;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::walk::has_effects;
use tsrs_checker::typed::{AssignOp, Expr, ExprKind, Type};

/// If the assignment only adds text to the end of `name`, returns the parts
/// added. That covers `s += x` and also `s = s + x`, which would otherwise copy
/// the whole string every time.
pub(crate) fn appended<'a>(name: &str, op: AssignOp, value: &'a Expr) -> Option<&'a [Expr]> {
    match (op, &value.kind) {
        (AssignOp::Add, _) => Some(std::slice::from_ref(value)),
        (AssignOp::Set, ExprKind::Concat(parts)) => match &parts[0].kind {
            ExprKind::Variable(first) | ExprKind::SharedVariable(first) if first == name => {
                Some(&parts[1..])
            }
            _ => None,
        },
        _ => None,
    }
}

impl Generator {
    /// Assignment to a variable that no closure shares.
    pub(crate) fn variable_assignment(&mut self, name: &str, op: AssignOp, value: &Expr) {
        if value.ty.is_string()
            && let Some(added) = appended(name, op, value)
        {
            let added = self.joined(added);
            self.line(&format!("{}.append({added});", rust_name(name)));
            return;
        }
        if op == AssignOp::Divide && !is_nonzero_literal(value) {
            self.need(Need::Div);
            let name = rust_name(name);
            let value = self.expression(value);
            self.line(&format!("{name} = __div({name}, {value});"));
            return;
        }
        if op == AssignOp::Remainder && value.ty == Type::Number {
            self.need(Need::Rem);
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
        let value = self.whole(value);
        self.line(&format!("{} {operator} {value};", rust_name(name)));
    }

    /// `name op value` where `name` is a shared variable.
    pub(crate) fn shared_assignment(&mut self, name: &str, op: AssignOp, value: &Expr) {
        let target = rust_name(name);
        if value.ty.is_string()
            && let Some(added) = appended(name, op, value)
            && !added.iter().any(has_effects)
        {
            let added = self.joined(added);
            self.line(&format!("{target}.append({added});"));
            return;
        }
        let new = match binary_op(op) {
            // Read, then evaluate the value, then write: the order JS uses.
            Some(op) => {
                let old = Expr {
                    ty: value.ty.clone(),
                    kind: ExprKind::SharedVariable(name.to_string()),
                };
                self.expression(&combine(op, old, value.clone()))
            }
            None => self.expression(value),
        };
        self.line(&format!("{target}.set({new});"));
    }

    pub(crate) fn element_assignment(
        &mut self,
        object: &Expr,
        index: &Expr,
        op: AssignOp,
        value: &Expr,
    ) {
        let Some(op) = binary_op(op) else {
            let object = self.borrowed(object);
            let index = self.index_text(index);
            let value = self.expression(value);
            self.line(&format!("{object}.set({index}, {value});"));
            return;
        };
        // `a[i] += v` reads the element, then evaluates `v`, then writes. If any
        // part calls a function, name the parts so each is evaluated only once.
        if ![object, index, value].into_iter().any(has_effects) {
            let old = element_at(object.clone(), index.clone(), &value.ty);
            let new = combine(op, old, value.clone());
            let object = self.borrowed(object);
            let index = self.index_text(index);
            let new = self.expression(&new);
            self.line(&format!("{object}.set({index}, {new});"));
            return;
        }
        let array = variable("__array", object.ty.clone());
        let position = variable("__index", index.ty.clone());
        let old = variable("__old", value.ty.clone());
        self.line("{");
        self.depth += 1;
        let object = self.expression(object);
        self.line(&format!("let __array = {object};"));
        let index = self.expression(index);
        self.line(&format!("let __index = {index};"));
        let read = element_at(array, position, &value.ty);
        let read = self.expression(&read);
        self.line(&format!("let __old = {read};"));
        let new = combine(op, old, value.clone());
        let new = self.expression(&new);
        self.line(&format!("__array.set(__index, {new});"));
        self.depth -= 1;
        self.line("}");
    }
}
