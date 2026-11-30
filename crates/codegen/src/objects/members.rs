//! Methods, object values and field assignment.

use crate::expressions::binary_op;
use crate::expressions::combine;
use crate::expressions::variable;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::walk::has_effects;
use tsrs_checker::typed::{AssignOp, Expr, ExprKind, Function};

impl Generator {
    pub(crate) fn member(
        &mut self,
        owner: &str,
        function: &Function,
        name: &str,
        takes_self: bool,
    ) {
        self.loop_count = 0;
        self.last_comment_line = 0;
        self.source_comment(function.line);
        self.mark(function.line);
        let mut params = self.parameters(function);
        if takes_self {
            self.need(Need::Rc);
            // `self` is the handle itself, so a method can hand out `this`.
            params.insert(0, "self: &Rc<Self>".to_string());
        }
        let returns = self.type_text(&function.return_type);
        self.signature(false, name, &params, &function.return_type, &returns);
        self.stack_check(&format!("{owner}.{}", function.name));
        self.share_parameters(&function.params);
        self.block(&function.body);
        self.line("}");
    }

    /// `Rc::new(Name { field: Cell::new(value), ... })`. The fields are evaluated
    /// in the order written, as in JS.
    pub(crate) fn object_value(&mut self, name: &str, fields: &[(String, Expr)]) -> String {
        self.need(Need::Rc);
        let fields: Vec<String> = fields
            .iter()
            .map(|(field, value)| {
                let cell = self.field_cell(name, &value.ty);
                let value = self.expression(value);
                format!("{}: {cell}::new({value})", rust_name(field))
            })
            .collect();
        let name = rust_name(name);
        if fields.is_empty() {
            format!("Rc::new({name} {{}})")
        } else {
            format!("Rc::new({name} {{ {} }})", fields.join(", "))
        }
    }

    pub(crate) fn field_assignment(
        &mut self,
        object: &Expr,
        field: &str,
        op: AssignOp,
        value: &Expr,
    ) {
        let target = rust_name(field);
        let Some(op) = binary_op(op) else {
            let object = self.borrowed(object);
            let value = self.expression(value);
            self.line(&format!("{object}.{target}.set({value});"));
            return;
        };
        let read = |object: Expr| Expr {
            ty: value.ty.clone(),
            kind: ExprKind::Field {
                object: Box::new(object),
                field: field.to_string(),
            },
        };
        // `o.f += v` reads the field, then evaluates `v`, then writes. If either
        // side calls a function, name the parts so each is evaluated once.
        if !has_effects(object) && !has_effects(value) {
            let new = combine(op, read(object.clone()), value.clone());
            let object = self.borrowed(object);
            let new = self.expression(&new);
            self.line(&format!("{object}.{target}.set({new});"));
            return;
        }
        self.line("{");
        self.depth += 1;
        let held = variable("__object", object.ty.clone());
        let object = self.expression(object);
        self.line(&format!("let __object = {object};"));
        let current = self.expression(&read(held));
        self.line(&format!("let __old = {current};"));
        let new = combine(op, variable("__old", value.ty.clone()), value.clone());
        let new = self.expression(&new);
        self.line(&format!("__object.{target}.set({new});"));
        self.depth -= 1;
        self.line("}");
    }
}
