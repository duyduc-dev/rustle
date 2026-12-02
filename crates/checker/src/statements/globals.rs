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
        let source = value;
        // The first assignment of a variable that writes no type declares it.
        if let Some(constant) = self.untyped_globals.remove(name) {
            let literal = constant && self.is_literal_text(value);
            let value = self.inferred(value, constant)?;
            if literal {
                self.literal_globals.insert(name.to_string());
            }
            self.declare_global(name, value.ty.clone());
            return Some(typed::StmtKind::AssignGlobal {
                name: name.to_string(),
                value,
            });
        }
        // Unknown if its first value was wrong, which has been reported.
        let target = self.globals.get(name)?.clone();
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
        // What it holds now is what the value says.
        if let Some(id) = self.global_ids.get(name).copied() {
            self.note_assigned(id, source, Some(&value));
        }
        Some(typed::StmtKind::AssignGlobal {
            name: name.to_string(),
            value,
        })
    }
}
