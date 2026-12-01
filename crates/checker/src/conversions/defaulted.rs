//! The default of a name in a destructuring, used where the value is
//! `undefined`.

use crate::conversions::is_ambiguous;
use crate::conversions::nothing_of;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Nothing, Type};

impl Checker {
    pub(crate) fn defaulted(
        &mut self,
        value: &ast::Expr,
        fallback: &ast::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let found = self.either(value, None)?;
        if is_ambiguous(&found) {
            let message = format!(
                "`{name}` may get `null` or `undefined`, which tsrs cannot tell apart, so it \
                 cannot have a default"
            );
            return self.fail(fallback.pos, message);
        }
        // `null` is a value like any other here, unlike for `??`.
        let (Type::Nullable(inner, _), Some(Nothing::Undefined)) =
            (&found.ty, nothing_of(&found.ty))
        else {
            let message = format!(
                "`{name}` is a `{}`, never `undefined`, so its default is never used",
                type_name(&found.ty)
            );
            return self.fail(fallback.pos, message);
        };
        let inner = (**inner).clone();
        let fallback = self.expect(fallback, &inner)?;
        Some(typed::Expr {
            ty: inner,
            kind: typed::ExprKind::Coalesce {
                left: Box::new(found),
                right: Box::new(fallback),
            },
        })
    }
}
