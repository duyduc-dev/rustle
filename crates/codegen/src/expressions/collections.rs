//! Arrays and strings: literals, parts and text.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    /// A value turned into text.
    pub(crate) fn text_of(&mut self, inner: &Expr) -> String {
        self.uses_str = true;
        // A narrowed union has the same text as the value it came from.
        let inner = match &inner.kind {
            ExprKind::Convert(whole)
                if matches!(inner.ty, Type::Union(_)) && matches!(whole.ty, Type::Union(_)) =>
            {
                whole
            }
            _ => inner,
        };
        match &inner.ty {
            Type::Union(members) => self.union_text(inner, members),
            _ => format!("Str::from({})", self.expression(inner)),
        }
    }

    pub(crate) fn array_literal_text(&mut self, items: &[Expr]) -> String {
        self.uses_array = true;
        if items.is_empty() {
            return "Array::new()".to_string();
        }
        let items: Vec<String> = items.iter().map(|item| self.array_item(item)).collect();
        format!("Array::from_vec(vec![{}])", items.join(", "))
    }

    /// `array[index]` and `string[index]`.
    pub(crate) fn get_text(&mut self, object: &Expr, index: &Expr) -> String {
        let object = self.borrowed(object);
        format!("{object}.get({})", self.expression(index))
    }

    /// `s.slice(start, end)`
    pub(crate) fn slice_text(
        &mut self,
        object: &Expr,
        start: Option<&Expr>,
        end: Option<&Expr>,
    ) -> String {
        match (start, end) {
            (None, _) => self.expression(object),
            (Some(start), None) => {
                let object = self.borrowed(object);
                format!("{object}.slice_from({})", self.expression(start))
            }
            (Some(start), Some(end)) => {
                let object = self.borrowed(object);
                let start = self.expression(start);
                format!("{object}.slice({start}, {})", self.expression(end))
            }
        }
    }
}
