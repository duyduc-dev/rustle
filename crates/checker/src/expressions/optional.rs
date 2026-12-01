//! `?.`

use crate::diagnostics::describe;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BinaryOp, BindingId, ExprKind, Nothing, Pos, Type};

/// The parts of `object?.rest`.
pub(crate) struct Chain<'a> {
    pub(crate) object: &'a ast::Expr,
    pub(crate) id: BindingId,
    pub(crate) name: &'a str,
    pub(crate) body: &'a ast::Expr,
}

impl Checker {
    /// `statement` is set where the result is not used, so that the call at the
    /// end may return nothing.
    pub(crate) fn optional(
        &mut self,
        pos: Pos,
        chain: Chain,
        statement: bool,
    ) -> Option<typed::Expr> {
        // `items.find(...)?.name`: here too, "nothing" becomes `null`.
        let object = match &chain.object.kind {
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if matches!(method.as_str(), "find" | "findLast" | "at" | "get") => {
                self.method_before_fallback(chain.object.pos, object, method, args)?
            }
            _ => self.raw(chain.object, None)?,
        };
        let Type::Nullable(inner, _) = &object.ty else {
            let subject = describe(chain.object);
            let message = format!("{subject} is never `null`: write `.` instead of `?.`");
            return self.fail(pos, message);
        };
        self.variables.insert(chain.id, (**inner).clone());
        let body = if statement {
            self.call_statement(chain.body)?
        } else {
            self.chain_end(chain.body)?
        };
        let ty = match &body.ty {
            // With a part that may be `null`, the chain may give either: it is
            // typed as that part, and may be used only where both do the same.
            Type::Void | Type::Nullable(..) => body.ty.clone(),
            other => Type::Nullable(Box::new(other.clone()), Nothing::Undefined),
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Optional {
                object: Box::new(object),
                name: chain.name.to_string(),
                body: Box::new(body),
            },
        })
    }

    /// What follows the `?.`. A chain may itself end in "nothing", so a method
    /// that can give that is allowed here, as in `a?.get(k) ?? 0`.
    fn chain_end(&mut self, body: &ast::Expr) -> Option<typed::Expr> {
        match &body.kind {
            ExprKind::MethodCall {
                object,
                method,
                args,
            } if matches!(method.as_str(), "find" | "findLast" | "at" | "get") => {
                let call = self.method_before_fallback(body.pos, object, method, args)?;
                if call.ty == Type::Void {
                    let message = format!("`{method}` does not return a value");
                    return self.fail(body.pos, message);
                }
                Some(call)
            }
            _ => self.exact(body, None),
        }
    }

    /// JS gives `undefined` for a chain cut short, which is not `===` to `null`.
    /// So a chain may only be compared with what is never `null`.
    pub(crate) fn chain_comparison(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> Option<()> {
        let equality = matches!(op, BinaryOp::Equal | BinaryOp::NotEqual);
        let is_chain = |expr: &ast::Expr| matches!(expr.kind, ExprKind::Optional { .. });
        if !equality || !(is_chain(left) || is_chain(right)) {
            return Some(());
        }
        if is_chain(left) && is_chain(right) {
            return self.fail(pos, "two uses of `?.` cannot be compared");
        }
        let other = if is_chain(left) { right } else { left };
        let may_be_null = matches!(other.kind, ExprKind::Null)
            || matches!(&other.kind, ExprKind::Variable { id, .. }
                if matches!(self.variables[id], Type::Nullable(_, Nothing::Null)));
        if may_be_null {
            let message = "`?.` can give `undefined`, so it cannot be compared with what may be \
                           `null`";
            return self.fail_with_help(pos, message, "give it a fallback with `??` first");
        }
        Some(())
    }
}
