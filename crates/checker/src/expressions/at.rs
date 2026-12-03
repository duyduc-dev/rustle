//! `at`, of arrays and strings, which JS lets give `undefined`.

use crate::state::Checker;
use crate::typed::{self, ListMethod, StringMethod};
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `array.at(index)`
    pub(crate) fn array_at(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let index = self.at_index(pos, args)?;
        // Where the items may be `null`, so may the result: see `is_ambiguous`.
        let ty = match element {
            Type::Nullable(..) => element,
            _ => Type::Nullable(Box::new(element), Nothing::Undefined),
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
    ) -> Option<typed::Expr> {
        let index = self.at_index(pos, args)?;
        Some(typed::Expr {
            ty: Type::Nullable(Box::new(Type::String), Nothing::Undefined),
            kind: typed::ExprKind::StringCall {
                object: Box::new(object),
                method: StringMethod::At,
                args: vec![index],
            },
        })
    }

    /// `string.codePointAt(index)`: a number, or `undefined` past the end.
    pub(crate) fn string_code_point_at(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        self.argument_range(pos, "codePointAt", args.len(), 1, 1)?;
        let index = self.any_number(&args[0])?;
        Some(typed::Expr {
            ty: Type::Nullable(Box::new(Type::Number), Nothing::Undefined),
            kind: typed::ExprKind::StringCall {
                object: Box::new(object),
                method: StringMethod::CodePointAt,
                args: vec![index],
            },
        })
    }

    fn at_index(&mut self, pos: Pos, args: &[ast::Expr]) -> Option<typed::Expr> {
        self.argument_range(pos, "at", args.len(), 1, 1)?;
        self.any_number(&args[0])
    }
}
