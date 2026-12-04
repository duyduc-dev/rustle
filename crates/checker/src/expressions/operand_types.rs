//! Which types each binary operator accepts.

use crate::conversions::CHECK_FIRST;
use crate::expressions::{is_numeric, symbol};
use crate::state::Checker;
use crate::type_name::type_name;
use tsrs_frontend::ast::{BinaryOp, Pos, Type};

impl Checker {
    /// `None` after reporting why `op` cannot be used on an `a` and a `b`.
    pub(crate) fn check_operand_types(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        a: &Type,
        b: &Type,
    ) -> Option<()> {
        use BinaryOp::*;
        let both_string = *a == Type::String && *b == Type::String;
        let both_boolean = *a == Type::Boolean && *b == Type::Boolean;
        // Objects and elements compare by identity, as in JS.
        let same_object = a == b
            && matches!(
                a,
                Type::Object(_) | Type::Element | Type::Input | Type::Date | Type::Function { .. }
            );
        let both_numeric = is_numeric(a) && is_numeric(b);
        let needs = match op {
            And | Or if !both_boolean => Some("`boolean` operands"),
            Add | Subtract | Multiply | Divide | Remainder if !both_numeric => Some("numbers"),
            _ if op.is_bitwise() && !both_numeric => Some("numbers"),
            // Strings can be compared too.
            Less | LessEqual | Greater | GreaterEqual if !both_numeric && !both_string => {
                Some("numbers")
            }
            _ => None,
        };
        if let Some(needs) = needs {
            return self.wrong_operands(pos, op, needs, a, b);
        }
        let comparable = both_boolean || both_numeric || both_string || same_object;
        if matches!(op, Equal | NotEqual) && !comparable {
            return self.not_comparable(pos, a, b);
        }
        Some(())
    }

    fn wrong_operands(
        &mut self,
        pos: Pos,
        op: BinaryOp,
        needs: &str,
        a: &Type,
        b: &Type,
    ) -> Option<()> {
        let message = format!(
            "operator `{}` needs {needs}, found `{}` and `{}`",
            symbol(op),
            type_name(a),
            type_name(b)
        );
        if matches!(a, Type::Nullable(..)) || matches!(b, Type::Nullable(..)) {
            let help = "check for `null` first, or give a fallback with `??`";
            return self.fail_with_help(pos, message, help);
        }
        self.fail_on_union(pos, message, a, b)
    }

    fn not_comparable(&mut self, pos: Pos, a: &Type, b: &Type) -> Option<()> {
        if matches!((a, b), (Type::Array(..), Type::Array(..))) {
            return self.fail(pos, "comparing arrays is not supported yet");
        }
        if matches!((a, b), (Type::Tuple(_), Type::Tuple(_))) {
            return self.fail(pos, "comparing tuples is not supported yet");
        }
        let message = format!("cannot compare `{}` with `{}`", type_name(a), type_name(b));
        self.fail_on_union(pos, message, a, b)
    }

    /// Reports `message`, with help if a union that needs a check is the cause.
    fn fail_on_union(&mut self, pos: Pos, message: String, a: &Type, b: &Type) -> Option<()> {
        if matches!(a, Type::Union(_)) || matches!(b, Type::Union(_)) {
            return self.fail_with_help(pos, message, CHECK_FIRST);
        }
        if matches!(a, Type::Tagged(_)) || matches!(b, Type::Tagged(_)) {
            let help = "check which each one is first, with its `kind`";
            return self.fail_with_help(pos, message, help);
        }
        self.fail(pos, message)
    }
}
