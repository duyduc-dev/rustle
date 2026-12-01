//! Reading something inside an item of an array: `a[i][j]`, `items[i].x`.
//!
//! `get` would give a handle of its own to the item, only to drop it at once,
//! which costs much in a busy loop. `with_item` lends the item instead.

use crate::generator::Generator;
use crate::walk::{children, has_effects};
use tsrs_checker::typed::{Expr, ExprKind, Type};

/// May this run while an array is lent? Not if it can run code of the program or
/// the page, which might change that array.
pub(crate) fn is_quiet(expr: &Expr) -> bool {
    fn calls_page(expr: &Expr) -> bool {
        matches!(expr.kind, ExprKind::Dom { .. }) || children(expr).into_iter().any(calls_page)
    }
    !has_effects(expr) && !calls_page(expr)
}

/// The array and position of `array[index]`.
fn item_of(expr: &Expr) -> Option<(&Expr, &Expr)> {
    match &expr.kind {
        ExprKind::ElementAt { object, index } if matches!(object.ty, Type::Array(..)) => {
            Some((object, index))
        }
        _ => None,
    }
}

impl Generator {
    /// `read(item)` for `item`, if that is an item of an array: written with the
    /// item lent. The caller has seen that what `read` writes is quiet.
    pub(crate) fn lent_item(
        &mut self,
        item: &Expr,
        read: &mut dyn FnMut(&mut Generator, &str) -> String,
    ) -> Option<String> {
        let (array, index) = item_of(item)?;
        self.lent_count += 1;
        let name = format!("__item{}", self.lent_count);
        // The array may be an item itself, whose position must then be quiet.
        if item_of(array).is_some() && is_quiet(index) {
            return self.lent_item(array, &mut |this, outer| {
                let index = this.index_text(index);
                let body = read(this, &name);
                format!("{outer}.with_item({index}, |{name}| {body})")
            });
        }
        let array = self.borrowed(array);
        // Worked out before the array is lent, so it may do anything.
        let index = self.index_text(index);
        let body = read(self, &name);
        Some(format!("{array}.with_item({index}, |{name}| {body})"))
    }
}
