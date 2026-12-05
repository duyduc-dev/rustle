//! Arrays: literals, indexes and loops over them.

use crate::conversions::is_readonly_view;
use crate::conversions::{is_wider_text, to_number};
use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

impl Checker {
    /// The list a `for ... of` walks.
    pub(crate) fn iterable(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let found = self.value(expr, None)?;
        // A map goes through its `[key, value]` pairs, as in JS.
        if let Type::Map(key, value) = found.ty.clone() {
            let pair = Type::Tuple(vec![*key, *value]);
            return Some(typed::Expr {
                ty: Type::Array(Box::new(pair), tsrs_frontend::ast::Access::Full),
                kind: typed::ExprKind::CollectionCall {
                    object: Box::new(found),
                    method: crate::typed::CollectionMethod::Entries,
                    args: Vec::new(),
                },
            });
        }
        Some(found)
    }

    /// An index into a string or an array.
    pub(crate) fn index_value(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        // Whole literals such as `a[0]` are written as integers.
        let checked = self.value(expr, Some(&Type::I32))?;
        if !is_numeric(&checked.ty) {
            let found = type_name(&checked.ty);
            return self.fail(
                expr.pos,
                format!("an index must be a number, found `{found}`"),
            );
        }
        Some(checked)
    }

    /// The element type comes from the surroundings if they give one, and
    /// otherwise from the first element.
    pub(crate) fn array_literal(
        &mut self,
        pos: Pos,
        elements: &[ast::Expr],
        expected: Option<&Type>,
        // For a variable that writes no type, whole numbers make a `number[]`.
        whole_as_number: bool,
    ) -> Option<typed::Expr> {
        if let Some(Type::Tuple(items)) = expected {
            return self.tuple_literal(pos, elements, items);
        }
        let mut items = Vec::new();
        let element = match expected {
            Some(Type::Array(element, _)) => (**element).clone(),
            _ => {
                let Some(first) = elements.first() else {
                    return self.fail_with_help(
                        pos,
                        "cannot tell the element type of an empty array",
                        "declare a variable with a type, such as `const items: number[] = []`",
                    );
                };
                let (first, element) = match &first.kind {
                    ExprKind::Spread(source) => self.spread_items(source)?,
                    _ => {
                        let mut first = self.value(first, None)?;
                        if whole_as_number {
                            first = to_number(first);
                        }
                        let element = first.ty.clone();
                        (first, element)
                    }
                };
                items.push(Some(first));
                element
            }
        };
        if element.is_undefinable() {
            let message = "`undefined` cannot be held in a collection yet";
            return self.fail_with_help(pos, message, "use `T | null` here");
        }
        // Check every element before giving up on any of them.
        for item in &elements[items.len()..] {
            items.push(match &item.kind {
                ExprKind::Spread(source) => {
                    self.spread_items(source).and_then(|(spread, found)| {
                        // Some texts are strings, and the same in Rust.
                        let same_in_rust =
                            is_wider_text(&found, &element) || is_readonly_view(&found, &element);
                        if found == element || same_in_rust {
                            return Some(spread);
                        }
                        let expected = type_name(&element);
                        let found = type_name(&found);
                        let message = format!("expected `{expected}` items, found `{found}`");
                        self.fail(item.pos, message)
                    })
                }
                _ => self.expect(item, &element),
            });
        }
        Some(typed::Expr {
            ty: Type::Array(Box::new(element), Access::Full),
            kind: typed::ExprKind::ArrayLiteral(items.into_iter().collect::<Option<Vec<_>>>()?),
        })
    }

    /// `...source` in an array literal, and the type of the items it adds.
    fn spread_items(&mut self, source: &ast::Expr) -> Option<(typed::Expr, Type)> {
        let (source, item) = self.walked(source)?;
        let spread = typed::Expr {
            ty: item.clone(),
            kind: typed::ExprKind::Spread(Box::new(source)),
        };
        Some((spread, item))
    }

    pub(crate) fn index(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        index: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let object_ast = object;
        let asks_if_there = std::mem::take(&mut self.reading_nullable);
        let object = self.value(object, None);
        if let Some(record) = &object
            && let Type::Record(value, kind) = &record.ty
        {
            let (value, kind) = ((**value).clone(), kind.clone());
            let key = self.record_key(index, &kind);
            // In `for (const k in r)`, `r[k]` is there.
            if let (
                ast::ExprKind::Variable { id: record, .. },
                ast::ExprKind::Variable { id: at, .. },
            ) = (&object_ast.kind, &index.kind)
                && !asks_if_there
                && self.present_keys.contains(&(*record, *at))
            {
                return Some(self.record_get_present(object?, key?, &value));
            }
            return Some(self.record_get(object?, key?, &value, &kind));
        }
        if let Some(tuple) = &object
            && matches!(tuple.ty, Type::Tuple(_))
        {
            return self.tuple_item(object?, index);
        }
        let index = self.index_value(index);
        let (object, index) = (object?, index?);
        if matches!(object.ty, Type::Nullable(..)) {
            return self.may_be_null(object_ast, &object.ty);
        }
        let (object, index) = (Box::new(object), Box::new(index));
        match &object.ty {
            Type::String => Some(typed::Expr {
                ty: Type::String,
                kind: typed::ExprKind::CharAt { object, index },
            }),
            // Where `undefined` is wanted, an index past the end gives it, as in JS.
            Type::Array(element, _)
                if matches!(expected, Some(Type::Nullable(_, Nothing::Undefined)))
                    && !matches!(**element, Type::Nullable(..)) =>
            {
                Some(typed::Expr {
                    ty: Type::Nullable(element.clone(), Nothing::Undefined),
                    kind: typed::ExprKind::ListCall {
                        object,
                        method: typed::ListMethod::Lookup,
                        args: vec![*index],
                    },
                })
            }
            Type::Array(element, _) => Some(typed::Expr {
                ty: (**element).clone(),
                kind: typed::ExprKind::ElementAt { object, index },
            }),
            Type::Union(_) | Type::Tagged(_) => {
                let message = format!("`{}` cannot be indexed", type_name(&object.ty));
                self.needs_narrowing(pos, object_ast, message, Some(&Type::String))
            }
            other => {
                let found = type_name(other);
                self.fail(pos, format!("`{found}` cannot be indexed"))
            }
        }
    }
}
