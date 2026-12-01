//! Arrays and strings: literals, parts and text.

use crate::expressions::is_quiet;
use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{Expr, ExprKind, Type};

impl Generator {
    /// A value turned into text.
    pub(crate) fn text_of(&mut self, inner: &Expr) -> String {
        self.need(Need::Str);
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
        self.need(Need::Array);
        if items.is_empty() {
            return "Array::new()".to_string();
        }
        if items
            .iter()
            .any(|item| matches!(item.kind, ExprKind::Spread(_)))
        {
            return self.spread_array_text(items);
        }
        let items: Vec<String> = items.iter().map(|item| self.array_item(item)).collect();
        format!("Array::from_vec(vec![{}])", items.join(", "))
    }

    /// An array literal with a `...`, built one part after the other.
    fn spread_array_text(&mut self, items: &[Expr]) -> String {
        let mut lines = vec!["{".to_string(), "let mut __items = Vec::new();".to_string()];
        for item in items {
            lines.push(match &item.kind {
                ExprKind::Spread(source) => {
                    format!("__items.extend({}.iter());", self.borrowed(source))
                }
                _ => format!("__items.push({});", self.array_item(item)),
            });
        }
        lines.push("Array::from_vec(__items)".to_string());
        format!("{}\n}}", lines.join("\n    "))
    }

    /// `array[index]` and `string[index]`.
    pub(crate) fn get_text(&mut self, object: &Expr, index: &Expr) -> String {
        if is_quiet(index) {
            let lent = self.lent_item(object, &mut |this, item| {
                format!("{item}.get({})", this.index_text(index))
            });
            if let Some(text) = lent {
                return text;
            }
        }
        let object = self.borrowed(object);
        format!("{object}.get({})", self.index_text(index))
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
