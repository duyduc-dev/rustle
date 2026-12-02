//! Tuples: `[number, string]` literals and `tuple[0]`.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    /// `[a, b]` where a tuple of these `items` is wanted.
    pub(crate) fn tuple_literal(
        &mut self,
        pos: Pos,
        elements: &[ast::Expr],
        items: &[Type],
    ) -> Option<typed::Expr> {
        if let Some(spread) = elements
            .iter()
            .find(|element| matches!(element.kind, ExprKind::Spread(_)))
        {
            return self.fail(spread.pos, "`...` is not supported in a tuple");
        }
        if elements.len() != items.len() {
            let message = format!("expected {} items, found {}", items.len(), elements.len());
            return self.fail(pos, message);
        }
        // Check every item before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = elements
            .iter()
            .zip(items)
            .map(|(element, ty)| self.expect(element, ty))
            .collect();
        Some(typed::Expr {
            ty: Type::Tuple(items.to_vec()),
            kind: typed::ExprKind::TupleLiteral(checked.into_iter().collect::<Option<Vec<_>>>()?),
        })
    }

    /// Which item `index` names. It must be a whole number that is written out,
    /// because each item has a type of its own.
    pub(crate) fn tuple_position(&mut self, tuple: &Type, index: &ast::Expr) -> Option<usize> {
        let Type::Tuple(items) = tuple else {
            return None;
        };
        let ExprKind::Number(at) = index.kind else {
            let message = "an item of a tuple is read with a number that is written out: `p[0]`";
            return self.fail(index.pos, message);
        };
        if at.fract() != 0.0 || at < 0.0 || at >= items.len() as f64 {
            let message = format!(
                "a `{}` has no item `{}`: it has {} items",
                type_name(tuple),
                at,
                items.len()
            );
            return self.fail(index.pos, message);
        }
        Some(at as usize)
    }

    /// `tuple[0]`
    pub(crate) fn tuple_item(
        &mut self,
        object: typed::Expr,
        index: &ast::Expr,
    ) -> Option<typed::Expr> {
        let at = self.tuple_position(&object.ty, index)?;
        let Type::Tuple(items) = &object.ty else {
            return None;
        };
        Some(typed::Expr {
            ty: items[at].clone(),
            kind: typed::ExprKind::TupleItem {
                object: Box::new(object),
                at,
            },
        })
    }
}
