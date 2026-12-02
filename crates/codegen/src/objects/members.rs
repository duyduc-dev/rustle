//! Methods, object values and field assignment.

use crate::expressions::binary_op;
use crate::expressions::combine;
use crate::expressions::variable;
use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use crate::throws::method_key;
use crate::types::is_optional_property;
use crate::walk::has_effects;
use tsrs_checker::typed::{AssignOp, Expr, ExprKind, Function, Type};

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
        let mut returns = self.type_text(&function.return_type);
        let mut return_type = function.return_type.clone();
        // A method or constructor that can throw returns the value, or the error.
        let throws = self.throwers.contains(&method_key(owner, &function.name));
        if throws {
            let value = if return_type == Type::Void {
                "()"
            } else {
                &returns
            };
            returns = format!("Result<{value}, Error>");
            return_type = Type::Error;
            self.need(Need::Error);
        }
        self.signature(false, name, &params, &return_type, &returns);
        self.result_function = throws;
        self.stack_check(&format!("{owner}.{}", function.name));
        self.share_parameters(&function.params);
        self.block(&function.body);
        self.result_function = false;
        if throws && function.return_type == Type::Void {
            self.depth += 1;
            self.line("Ok(())");
            self.depth -= 1;
        }
        self.line("}");
    }

    /// `Rc::new(Name { field: Cell::new(value), ... })`. The fields are evaluated
    /// in the order written, as in JS.
    pub(crate) fn object_value(&mut self, name: &str, fields: &[(String, Expr)]) -> String {
        self.need(Need::Rc);
        let fields: Vec<String> = fields
            .iter()
            .map(|(field, value)| {
                let stored = self.stored_type(name, field);
                let cell = self.field_cell(name, &stored);
                let value = self.stored_value(&stored, value);
                format!("{}: {cell}::new({value})", rust_name(field))
            })
            .collect();
        let registered = self.gc_types.contains(name);
        let mut fields = fields;
        if registered {
            fields.push("__slot: __rt::Slot::new()".to_string());
        }
        let name = rust_name(name);
        let made = if fields.is_empty() {
            format!("Rc::new({name} {{}})")
        } else {
            format!("Rc::new({name} {{ {} }})", fields.join(", "))
        };
        if registered {
            // The cycle collector must be able to find it.
            self.need(Need::Gc);
            format!("__rt::register({made})")
        } else {
            made
        }
    }

    /// How a property is kept in its struct.
    pub(crate) fn stored_type(&self, owner: &str, field: &str) -> Type {
        self.field_types[&(owner.to_string(), field.to_string())].clone()
    }

    /// `value` as it is put into a property kept as `stored`.
    fn stored_value(&mut self, stored: &Type, value: &Expr) -> String {
        if matches!(value.kind, ExprKind::Absent) {
            return "None".to_string();
        }
        let text = self.expression(value);
        // Writing an optional property, even `undefined`, makes it be there.
        if is_optional_property(stored) && !is_optional_property(&value.ty) {
            format!("Some({text})")
        } else {
            text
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
            let Type::Object(owner) = &object.ty else {
                unreachable!("only objects have properties to assign");
            };
            let stored = self.stored_type(owner, field);
            let object = self.borrowed(object);
            let value = self.stored_value(&stored, value);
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
