//! `sort`, whose callback compares two items.

use crate::closures::Context;
use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, ArrayMethod, ListMethod};
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `object.sort(compare)`
    pub(crate) fn sort(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let item = type_name(&element);
        let shape = format!("such as `(a: {item}, b: {item}): number => ...`");
        // Without one, JS compares the items as text: `10` before `9`.
        let [arg] = args else {
            if args.is_empty() && is_text_sortable(&element) {
                return Some(typed::Expr {
                    ty: object.ty.clone(),
                    kind: typed::ExprKind::ListCall {
                        object: Box::new(object),
                        method: ListMethod::SortDefault,
                        args: Vec::new(),
                    },
                });
            }
            if args.is_empty() {
                let message = "`sort` needs a function that compares two items";
                return self.fail_with_help(pos, message, shape);
            }
            self.wrong_argument_count(pos, "sort", 1, args.len());
            return None;
        };
        let context = Context {
            params: vec![element.clone(), element.clone()],
            returns: None,
        };
        let callback = self.callback(arg, context)?;
        let fits = matches!(&callback.ty, Type::Function { params, returns }
            if *params == [element.clone(), element.clone()] && is_numeric(returns));
        if !fits {
            let found = type_name(&callback.ty);
            let message = format!(
                "`sort` needs a function that takes two `{item}` items and returns a number, \
                 found `{found}`"
            );
            return self.fail_with_help(arg.pos, message, shape);
        }
        Some(typed::Expr {
            ty: object.ty.clone(),
            kind: typed::ExprKind::ArrayCall {
                object: Box::new(object),
                method: ArrayMethod::Sort,
                callback: Box::new(callback),
                index: None,
                initial: None,
                with_array: false,
            },
        })
    }
}

/// Items that JS can turn into text and compare: what `sort()` alone works on.
fn is_text_sortable(element: &Type) -> bool {
    matches!(
        element,
        Type::Number | Type::I32 | Type::String | Type::Text(_)
    )
}
