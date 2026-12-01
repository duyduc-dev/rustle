//! Assignment to a variable at the top of the file.

use crate::expressions;
use crate::state::Checker;
use crate::state::Place;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, AssignOp, Pos, Type};

impl Checker {
    pub(crate) fn global_assignment(
        &mut self,
        pos: Pos,
        name: &str,
        op: AssignOp,
        value: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let target = self.globals[name].clone();
        let value = if op == AssignOp::Set {
            self.expect(value, &target)?
        } else {
            // `x += v` is `x = x + v`. Any call might have changed `x`, so no
            // earlier check says what it holds.
            if matches!(
                target,
                Type::Nullable(..) | Type::Union(_) | Type::Tagged(_)
            ) {
                let message = format!("`{name}` is a `{}`", type_name(&target));
                let help = "copy it into a `const`, check that, and assign the result";
                return self.fail_with_help(pos, message, help);
            }
            let place = Place::Variable(name.to_string());
            let added = self.assigned_value(pos, &target, &place, op, value)?;
            let current = typed::Expr {
                ty: target.clone(),
                kind: typed::ExprKind::Global(name.to_string()),
            };
            expressions::updated(current, &target, op, added)
        };
        Some(typed::StmtKind::AssignGlobal {
            name: name.to_string(),
            value,
        })
    }
}
