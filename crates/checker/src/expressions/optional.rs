//! `?.`

use crate::conversions::collapse;
use crate::diagnostics::describe;
use crate::state::Checker;
use crate::typed;
use tsrs_frontend::ast::{self, BindingId, Nothing, Pos, Type};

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
        let object = collapse(self.raw_either(chain.object, None)?);
        let Type::Nullable(inner, _) = &object.ty else {
            let subject = describe(chain.object);
            let message = format!("{subject} is never `null`: write `.` instead of `?.`");
            return self.fail(pos, message);
        };
        self.variables.insert(chain.id, (**inner).clone());
        let body = if statement {
            self.call_statement(chain.body)?
        } else {
            self.either(chain.body, None)?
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
}
