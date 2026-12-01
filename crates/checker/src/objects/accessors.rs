//! Getters and setters: properties that are read and written by calling a
//! method of the class.

use crate::objects::MethodInfo;
use crate::state::Checker;
use crate::state::Place;
use crate::typed;
use tsrs_frontend::ast::{self, AssignOp, BinaryOp, ExprKind, Pos, Type};

/// The methods behind one such property. At least one of them is there.
#[derive(Clone, Default)]
pub(crate) struct AccessorInfo {
    /// The getter, whose name is the property's.
    pub(crate) get: Option<MethodInfo>,
    /// The setter, with its name.
    pub(crate) set: Option<(String, MethodInfo)>,
}

impl Checker {
    /// The accessors that `owner` has for `property`, if it has any.
    pub(crate) fn accessor(&self, owner: &str, property: &str) -> Option<AccessorInfo> {
        self.types[owner].accessors.get(property).cloned()
    }

    /// `object.property`, read by calling its getter.
    pub(crate) fn get_property(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        owner: &str,
        property: &str,
    ) -> Option<typed::Expr> {
        let Some(getter) = self.accessor(owner, property).and_then(|found| found.get) else {
            return self.fail(pos, format!("`{property}` has only a setter"));
        };
        if getter.private && self.class.as_deref() != Some(owner) {
            return self.fail(pos, format!("`{property}` is private to `{owner}`"));
        }
        Some(typed::Expr {
            ty: getter.signature.return_type,
            kind: typed::ExprKind::MethodCall {
                object: Box::new(object),
                method: property.to_string(),
                args: Vec::new(),
            },
        })
    }

    /// `object.property = value`, and `+=` and the like, which call the setter.
    pub(crate) fn set_property(
        &mut self,
        pos: Pos,
        (object_ast, object): (&ast::Expr, typed::Expr),
        owner: &str,
        property: &str,
        (op, value): (AssignOp, &ast::Expr),
    ) -> Option<typed::StmtKind> {
        let Some((setter, info)) = self.accessor(owner, property).and_then(|found| found.set)
        else {
            return self.fail(pos, format!("`{property}` has only a getter"));
        };
        if info.private && self.class.as_deref() != Some(owner) {
            return self.fail(pos, format!("`{property}` is private to `{owner}`"));
        }
        let wanted = info.signature.params.first()?.clone();
        let value = match combined(op) {
            None => self.assigned_value(pos, &wanted, &Place::Field(property.into()), op, value),
            Some(op) => self.updated(pos, object_ast, property, op, value, &wanted),
        }?;
        Some(typed::StmtKind::Call(typed::Expr {
            ty: Type::Void,
            kind: typed::ExprKind::MethodCall {
                object: Box::new(object),
                method: setter,
                args: vec![value],
            },
        }))
    }

    /// What `object.property op= value` gives the setter: the getter's answer
    /// and `value`, combined. The object is written down twice for that, so it
    /// must be one that can be.
    fn updated(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        property: &str,
        op: BinaryOp,
        value: &ast::Expr,
        wanted: &Type,
    ) -> Option<typed::Expr> {
        let simple = matches!(
            object.kind,
            ExprKind::Variable { .. } | ExprKind::Global(_) | ExprKind::This
        );
        if !simple {
            let message = format!("`{property}` can only be updated through a variable");
            let help = "keep the object in a `const` first";
            return self.fail_with_help(pos, message, help);
        }
        let current = ast::Expr {
            pos,
            kind: ExprKind::Member {
                object: Box::new(object.clone()),
                property: property.to_string(),
            },
        };
        let combined = ast::Expr {
            pos,
            kind: ExprKind::Binary {
                op,
                left: Box::new(current),
                right: Box::new(value.clone()),
            },
        };
        self.expect(&combined, wanted)
    }
}

/// The operator in `op=`. `None` for a plain `=`.
fn combined(op: AssignOp) -> Option<BinaryOp> {
    match op {
        AssignOp::Set => None,
        AssignOp::Add => Some(BinaryOp::Add),
        AssignOp::Subtract => Some(BinaryOp::Subtract),
        AssignOp::Multiply => Some(BinaryOp::Multiply),
        AssignOp::Divide => Some(BinaryOp::Divide),
        AssignOp::Remainder => Some(BinaryOp::Remainder),
    }
}
