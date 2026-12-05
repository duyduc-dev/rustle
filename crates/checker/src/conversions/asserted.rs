//! `value!`, `value as T` and `value as const`. TypeScript only believes them.
//! tsrs looks, and stops the program where one is wrong.

use crate::conversions::{converted, fits, involves_union, retyped, without_null, wrap};
use crate::dom::{as_input_query, dom};
use crate::objects::Freeze;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, DomOp};
use tsrs_frontend::ast::{self, Access, ExprKind, Type};

impl Checker {
    /// `value!`: it is there.
    pub(crate) fn present(
        &mut self,
        value: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let mut found = self.either(value, expected)?;
        if let Some(wanted @ Type::Input) = expected {
            found = as_input_query(found, wanted);
        }
        Some(taken_out(found))
    }

    /// `value as T`
    pub(crate) fn asserted(&mut self, value: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        if without_null(target) == &Type::Input {
            return self.as_input(value, target);
        }
        // A literal takes the type, as after a declaration.
        if matches!(
            value.kind,
            ExprKind::Null | ExprKind::Undefined | ExprKind::Number(_) | ExprKind::Array(_)
        ) {
            return self.expect(value, target);
        }
        let mut found = self.either(value, Some(target))?;
        // `x as T` of a `T | null` says that it is there.
        if matches!(found.ty, Type::Nullable(..)) && !matches!(target, Type::Nullable(..)) {
            found = taken_out(found);
        }
        if fits(&found.ty, target) {
            return Some(converted(found, target));
        }
        // `union as Member`: the same conversion as after a check, which stops
        // the program if the value is another member.
        if is_union(&found.ty) && fits(target, &found.ty) {
            return Some(typed::Expr {
                ty: target.clone(),
                kind: typed::ExprKind::Convert(Box::new(found)),
            });
        }
        self.convert(value, found, target)
    }

    /// `element as HTMLInputElement`, which the page is asked about.
    fn as_input(&mut self, value: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        let wanted = without_null(target);
        let found = self.either(value, Some(wanted))?;
        let mut found = as_input_query(found, wanted);
        // Said to be there: look for that first.
        if !matches!(target, Type::Nullable(..)) {
            found = taken_out(found);
        }
        let checked = match without_null(&found.ty) {
            Type::Input => found,
            Type::Element => {
                let ty = match &found.ty {
                    Type::Nullable(_, nothing) => Type::Nullable(Box::new(Type::Input), *nothing),
                    _ => Type::Input,
                };
                dom(DomOp::AsInput, ty, vec![found])
            }
            _ => {
                let message = format!(
                    "a `{}` cannot be an `HTMLInputElement`",
                    type_name(&found.ty)
                );
                return self.fail(value.pos, message);
            }
        };
        match target {
            Type::Nullable(_, nothing) if !matches!(checked.ty, Type::Nullable(..)) => {
                Some(wrap(checked, *nothing))
            }
            _ => Some(checked),
        }
    }

    /// `value satisfies T`: the value must fit `T`, and keeps its own type where
    /// that is one of the plain types and `T` is a union, as in TS. A written-out
    /// object or list takes `T`, as it would after a declaration.
    pub(crate) fn satisfied(&mut self, value: &ast::Expr, target: &Type) -> Option<typed::Expr> {
        let fitted = self.expect(value, target)?;
        let wide = matches!(target, Type::Nullable(..)) || involves_union(target);
        if wide && !matches!(value.kind, ExprKind::Object(_) | ExprKind::Array(_)) {
            let own = self.value(value, None)?;
            let plain = matches!(
                own.ty,
                Type::Number | Type::I32 | Type::String | Type::Boolean | Type::Text(_)
            );
            if plain {
                return Some(own);
            }
        }
        Some(fitted)
    }

    /// `value as const`: a text stays the text it is.
    pub(crate) fn as_const(
        &mut self,
        value: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        match &value.kind {
            ExprKind::String(units) => match String::from_utf16(units) {
                Ok(text) => self.expect(value, &Type::Text(vec![text])),
                Err(_) => self.value(value, expected),
            },
            ExprKind::Number(_) | ExprKind::Boolean(_) => self.value(value, expected),
            // A list written out that cannot be changed, nor the lists in it.
            ExprKind::Array(items) => {
                // Items of different types are a tuple, as TypeScript reads
                // `[name, item] as const`.
                if !matches!(expected, Some(Type::Array(..) | Type::Tuple(_)))
                    && let Some(tuple) = self.tuple_of_items(items)?
                {
                    return self.value(value, Some(&tuple));
                }
                let checked = self.value(value, expected)?;
                let ty = frozen(&checked.ty);
                Some(retyped(checked, &ty))
            }
            // An object written out, where no type says what it is: its fields are
            // `readonly`, and so are the lists and objects in it.
            ExprKind::Object(properties) if !matches!(expected, Some(Type::Object(_))) => {
                self.shaped_literal(value.pos, properties, Freeze::Deep)
            }
            ExprKind::Object(_) => self.value(value, expected),
            _ => self.fail(
                value.pos,
                "`as const` is only supported on a text, a number, a boolean, a list or an object written out",
            ),
        }
    }
}

impl Checker {
    /// The tuple type of a list written out whose items do not all have one type.
    /// `Some(None)` when they do, `None` when an item has an error.
    fn tuple_of_items(&mut self, items: &[ast::Expr]) -> Option<Option<Type>> {
        if items.len() < 2
            || items
                .iter()
                .any(|item| matches!(item.kind, ExprKind::Spread(_)))
        {
            return Some(None);
        }
        let types: Vec<Type> = items
            .iter()
            .map(|item| self.value(item, None).map(|checked| checked.ty))
            .collect::<Option<_>>()?;
        if types.iter().all(|ty| *ty == types[0]) {
            return Some(None);
        }
        Some(Some(Type::Tuple(types)))
    }
}

/// What is inside a value that may be missing, which the program stops without.
/// Anything else is given back as it is.
fn taken_out(value: typed::Expr) -> typed::Expr {
    match &value.ty {
        Type::Nullable(inner, _) => typed::Expr {
            ty: (**inner).clone(),
            kind: typed::ExprKind::Present(Box::new(value)),
        },
        _ => value,
    }
}

/// Is this a union of several types, which `as` can take one of?
fn is_union(ty: &Type) -> bool {
    matches!(ty, Type::Union(_) | Type::Tagged(_))
}

/// An array type, and the arrays inside it, as `readonly` ones.
fn frozen(ty: &Type) -> Type {
    match ty {
        Type::Array(element, _) => Type::Array(Box::new(frozen(element)), Access::ReadOnly),
        other => other.clone(),
    }
}

impl Checker {
    /// `Object.freeze({ ... })` and `Object.freeze([ ... ])`: the fields or items
    /// cannot be assigned. As in JS, an object or list inside can still change.
    pub(crate) fn frozen_value(
        &mut self,
        value: &ast::Expr,
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        match &value.kind {
            ExprKind::Object(properties) if !matches!(expected, Some(Type::Object(_))) => {
                self.shaped_literal(value.pos, properties, Freeze::Shallow)
            }
            ExprKind::Array(_) => {
                let checked = self.value(value, expected)?;
                let ty = match &checked.ty {
                    Type::Array(element, _) => Type::Array(element.clone(), Access::ReadOnly),
                    other => other.clone(),
                };
                Some(retyped(checked, &ty))
            }
            _ => self.value(value, expected),
        }
    }
}
