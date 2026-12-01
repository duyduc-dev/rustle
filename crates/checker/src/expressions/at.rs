//! `at`, of arrays and strings, which JS lets give `undefined`.

use crate::state::Checker;
use crate::typed::{self, ListMethod, StringMethod};
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `array.at(index)` on the left of `??`.
    pub(crate) fn array_at(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let index = self.at_index(pos, args)?;
        // `null` stands for "nothing there", also where the items may be it.
        let ty = match element {
            Type::Nullable(..) => element,
            _ => Type::Nullable(Box::new(element), Nothing::Null),
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::ListCall {
                object: Box::new(object),
                method: ListMethod::At,
                args: vec![index],
            },
        })
    }

    /// `string.at(index)`
    pub(crate) fn string_at(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        args: &[ast::Expr],
        before_fallback: bool,
    ) -> Option<typed::Expr> {
        if !before_fallback {
            return self.at_needs_fallback(pos);
        }
        let index = self.at_index(pos, args)?;
        Some(typed::Expr {
            ty: Type::Nullable(Box::new(Type::String), Nothing::Null),
            kind: typed::ExprKind::StringCall {
                object: Box::new(object),
                method: StringMethod::At,
                args: vec![index],
            },
        })
    }

    pub(crate) fn at_needs_fallback<T>(&mut self, pos: Pos) -> Option<T> {
        let message = "`at` can return `undefined`: give it a fallback with `??`";
        let help = "give a fallback: `items.at(i) ?? null`, or another value";
        self.fail_with_help(pos, message, help)
    }

    fn at_index(&mut self, pos: Pos, args: &[ast::Expr]) -> Option<typed::Expr> {
        self.argument_range(pos, "at", args.len(), 1, 1)?;
        self.any_number(&args[0])
    }
}
