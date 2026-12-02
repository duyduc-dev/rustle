//! `WeakRef`: `new WeakRef(value)` and `weak.deref()`.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Nothing, Pos, Type};

impl Checker {
    /// `new WeakRef(value)`. What it points to is the type of the value, or what
    /// is written.
    pub(crate) fn new_weak(
        &mut self,
        pos: Pos,
        written: Option<&Type>,
        value: &ast::Expr,
    ) -> Option<typed::Expr> {
        let value = self.value(value, None)?;
        if !matches!(value.ty, Type::Object(_) | Type::Element | Type::Input) {
            let found = type_name(&value.ty);
            let message = format!("a `WeakRef` holds an object or an element, found `{found}`");
            return self.fail(pos, message);
        }
        if let Some(Type::WeakRef(target)) = written
            && **target != value.ty
        {
            let (wanted, found) = (type_name(target), type_name(&value.ty));
            return self.fail(pos, format!("expected `{wanted}`, found `{found}`"));
        }
        Some(typed::Expr {
            ty: Type::WeakRef(Box::new(value.ty.clone())),
            kind: typed::ExprKind::NewWeak(Box::new(value)),
        })
    }

    /// A method of a `WeakRef` that points to `target`.
    pub(crate) fn weak_method(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        target: &Type,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if name != "deref" {
            let found = type_name(&object.ty);
            let message = format!("method `{name}` is not supported on `{found}`");
            return self.fail_with_help(pos, message, "a `WeakRef` has `deref`");
        }
        self.argument_range(pos, "deref", args.len(), 0, 0)?;
        Some(typed::Expr {
            // `undefined` when nothing holds the target any more.
            ty: Type::Nullable(Box::new(target.clone()), Nothing::Undefined),
            kind: typed::ExprKind::DerefWeak(Box::new(object)),
        })
    }
}
