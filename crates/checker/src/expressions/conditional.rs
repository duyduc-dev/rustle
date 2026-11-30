//! `condition ? a : b`. What the condition proves holds in the side it chooses.

use crate::conversions::{is_element, null, without_null};
use crate::expressions::{fitted, is_constant, is_numeric};
use crate::narrow::{self, Narrowed};
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

/// The parts of a conditional.
#[derive(Clone, Copy)]
pub(crate) struct Branches<'a> {
    pub(crate) condition: &'a ast::Expr,
    pub(crate) then_value: &'a ast::Expr,
    pub(crate) else_value: &'a ast::Expr,
}

impl Checker {
    /// A conditional whose result must be a `target`.
    pub(crate) fn conditional_as(
        &mut self,
        branches: Branches,
        target: &Type,
    ) -> Option<typed::Expr> {
        let (condition, then_known, else_known) = self.choose(branches.condition);
        let before = std::mem::replace(&mut self.narrowed, then_known);
        let then_value = self.expect(branches.then_value, target);
        self.narrowed = else_known;
        let else_value = self.expect(branches.else_value, target);
        self.narrowed = before;
        Some(conditional(
            target.clone(),
            condition?,
            then_value?,
            else_value?,
        ))
    }

    /// A conditional whose type comes from its two sides.
    pub(crate) fn conditional(
        &mut self,
        pos: Pos,
        branches: Branches,
        hint: Option<&Type>,
    ) -> Option<typed::Expr> {
        let (condition, then_known, else_known) = self.choose(branches.condition);
        let then_null = matches!(branches.then_value.kind, ExprKind::Null);
        let else_null = matches!(branches.else_value.kind, ExprKind::Null);
        if then_null && else_null {
            return self.fail(pos, "both sides of `? :` are `null`");
        }
        // `null` and number literals take the type of the other side, so that
        // side is checked first.
        let then_waits =
            then_null || (is_constant(branches.then_value) && !is_constant(branches.else_value));
        let mut sides = [
            (branches.then_value, then_known),
            (branches.else_value, else_known),
        ];
        if then_waits {
            sides.reverse();
        }
        let [(first, first_known), (second, second_known)] = sides;

        let before = std::mem::replace(&mut self.narrowed, first_known);
        let first_value = self.value(first, hint);
        self.narrowed = second_known;
        let second_value = match &first_value {
            Some(found) if matches!(second.kind, ExprKind::Null) => {
                let inner = without_null(&found.ty).clone();
                Some(null(Type::Nullable(Box::new(inner))))
            }
            Some(found) => {
                let hint = without_null(&found.ty).clone();
                self.value(second, Some(&hint))
            }
            None => self.value(second, hint),
        };
        self.narrowed = before;

        let (mut then_value, mut else_value) = (first_value?, second_value?);
        if then_waits {
            std::mem::swap(&mut then_value, &mut else_value);
        }
        let Some(ty) = common_type(&then_value.ty, &else_value.ty) else {
            let message = format!(
                "the two sides of `? :` have different types, `{}` and `{}`",
                type_name(&then_value.ty),
                type_name(&else_value.ty)
            );
            let help = "to allow both, give the result a union type, such as \
                        `const value: number | string = ...;`";
            return self.fail_with_help(pos, message, help);
        };
        Some(conditional(
            ty.clone(),
            condition?,
            fitted(then_value, &ty),
            fitted(else_value, &ty),
        ))
    }

    /// Checks the condition. Returns it with what is known on each side.
    fn choose(&mut self, condition: &ast::Expr) -> (Option<typed::Expr>, Narrowed, Narrowed) {
        let facts = self.facts(condition);
        let checked = self.condition(condition);
        let then_known = narrow::both(&self.narrowed, &facts.when_true);
        let else_known = narrow::both(&self.narrowed, &facts.when_false);
        (checked, then_known, else_known)
    }
}

fn conditional(
    ty: Type,
    condition: typed::Expr,
    then_value: typed::Expr,
    else_value: typed::Expr,
) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Conditional {
            condition: Box::new(condition),
            then_value: Box::new(then_value),
            else_value: Box::new(else_value),
        },
    }
}

/// The type that holds values of both types, if there is an obvious one.
fn common_type(a: &Type, b: &Type) -> Option<Type> {
    let (x, y) = (without_null(a), without_null(b));
    let inner = if x == y {
        x.clone()
    } else if is_numeric(x) && is_numeric(y) {
        Type::Number
    } else if is_element(x) && is_element(y) {
        Type::Element
    } else {
        return None;
    };
    let nullable = matches!(a, Type::Nullable(_)) || matches!(b, Type::Nullable(_));
    Some(if nullable {
        Type::Nullable(Box::new(inner))
    } else {
        inner
    })
}
