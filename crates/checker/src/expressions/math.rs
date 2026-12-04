//! `Math` and `**`.

use crate::conversions::to_number;
use crate::expressions::{is_constant, is_numeric};
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, MathFn};
use tsrs_frontend::ast::{self, Pos, Type};

fn math(ty: Type, func: MathFn, args: Vec<typed::Expr>) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::Math { func, args },
    }
}

impl Checker {
    pub(crate) fn math(
        &mut self,
        pos: Pos,
        func: MathFn,
        args: &[ast::Expr],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        use MathFn::*;
        let wanted = match func {
            // Any number of values, but at least one.
            Min | Max => None,
            Pow | Power | Atan2 | Hypot | Imul => Some(2),
            Random | DateNow | PerformanceNow | Pi | E | Ln2 | Ln10 | Log2e | Log10e | Sqrt2
            | Sqrt1Half => Some(0),
            _ => Some(1),
        };
        match wanted {
            Some(wanted) if args.len() != wanted => {
                self.wrong_argument_count(pos, func.name(), wanted, args.len());
                return None;
            }
            None if args.is_empty() => {
                let message = format!("`{}` needs at least 1 argument", func.name());
                return self.fail(pos, message);
            }
            _ => {}
        }
        if matches!(func, Min | Max)
            && let [only] = args
            && matches!(only.kind, ast::ExprKind::Spread(_))
        {
            return self.extreme_of_list(func, only);
        }
        // `Math.max(...a, 0)` is the largest of the list `[...a, 0]`.
        if matches!(func, Min | Max)
            && args
                .iter()
                .any(|arg| matches!(arg.kind, ast::ExprKind::Spread(_)))
        {
            let list = ast::Expr {
                pos,
                kind: ast::ExprKind::Array(args.to_vec()),
            };
            let spread = ast::Expr {
                pos,
                kind: ast::ExprKind::Spread(Box::new(list)),
            };
            return self.extreme_of_list(func, &spread);
        }
        if matches!(func, Abs | Min | Max) {
            return self.math_keeping_i32(func, args, expected);
        }
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .map(|arg| self.expect(arg, &Type::Number))
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        Some(math(Type::Number, func, args))
    }

    /// `Math.max(...list)` and `Math.min(...list)`. The one argument is the
    /// list itself, which codegen tells from a single number by its type.
    fn extreme_of_list(&mut self, func: MathFn, spread: &ast::Expr) -> Option<typed::Expr> {
        let ast::ExprKind::Spread(source) = &spread.kind else {
            unreachable!("the caller found a spread");
        };
        let list = self.value(source, None)?;
        let ty = match &list.ty {
            Type::Array(item, _) if matches!(**item, Type::I32) => Type::I32,
            Type::Array(item, _) if matches!(**item, Type::Number) => Type::Number,
            other => {
                let message = format!("`...` in `{}` needs a list of numbers", func.name());
                let found = type_name(other);
                return self.fail_with_help(spread.pos, message, format!("found `{found}`"));
            }
        };
        Some(math(ty, func, vec![list]))
    }

    /// `abs`, `min` and `max` of `i32` values give an `i32`, as `+` does.
    fn math_keeping_i32(
        &mut self,
        func: MathFn,
        args: &[ast::Expr],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let hint = expected.filter(|ty| is_numeric(ty));
        // Literals take the type of the other arguments, so those come first.
        let mut checked: Vec<Option<typed::Expr>> = args
            .iter()
            .map(|arg| {
                if is_constant(arg) {
                    None
                } else {
                    self.value(arg, hint)
                }
            })
            .collect();
        let others: Vec<&Type> = checked.iter().flatten().map(|value| &value.ty).collect();
        let literal_type = if others.is_empty() {
            hint.cloned()
        } else if others.iter().all(|ty| **ty == Type::I32) {
            Some(Type::I32)
        } else {
            Some(Type::Number)
        };
        for (arg, value) in args.iter().zip(&mut checked) {
            if is_constant(arg) {
                *value = self.value(arg, literal_type.as_ref());
            }
        }
        let mut values = Vec::new();
        for (arg, value) in args.iter().zip(checked) {
            let value = value?;
            values.push(if is_numeric(&value.ty) {
                value
            } else {
                self.convert(arg, value, &Type::Number)?
            });
        }
        if values.iter().all(|value| value.ty == Type::I32) {
            return Some(math(Type::I32, func, values));
        }
        let values = values.into_iter().map(to_number).collect();
        Some(math(Type::Number, func, values))
    }
}
