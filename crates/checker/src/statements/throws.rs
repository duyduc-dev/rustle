//! `throw` and `try` / `catch`.

use crate::narrow;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    pub(crate) fn throw(&mut self, pos: Pos, error: &ast::Expr) -> Option<typed::StmtKind> {
        let mut error = self.value(error, Some(&Type::Error))?;
        if self.is_error_class(&error.ty) {
            error = self.error_from(error);
        }
        if error.ty != Type::Error {
            let found = type_name(&error.ty);
            return self.fail(
                pos,
                format!("only an `Error` can be thrown, found `{found}`"),
            );
        }
        Some(typed::StmtKind::Throw(error))
    }

    /// The `finally` can run after any part of the body has run, so what the body
    /// assigned is not known there, nor after the whole statement.
    pub(crate) fn finally(
        &mut self,
        body: &[ast::Stmt],
        finalizer: &[ast::Stmt],
    ) -> Option<typed::StmtKind> {
        // An error that the body does not catch goes on after the `finally`.
        self.uses_try = true;
        let entry = self.narrowed.clone();
        let mut changed = HashSet::new();
        narrow::assigned(body, &mut changed);
        let checked_body = self.block(body);
        self.narrowed = narrow::without(&entry, &changed);
        let checked_finalizer = self.block(finalizer);
        narrow::assigned(finalizer, &mut changed);
        self.narrowed = narrow::without(&entry, &changed);
        Some(typed::StmtKind::Finally {
            body: checked_body,
            finalizer: checked_finalizer,
        })
    }

    /// The `catch` can run after any part of the `try` body has run, so what the
    /// body assigned is not known there, nor after the whole statement.
    pub(crate) fn try_catch(
        &mut self,
        body: &[ast::Stmt],
        catch: &ast::Catch,
    ) -> Option<typed::StmtKind> {
        self.uses_try = true;
        let entry = self.narrowed.clone();
        let mut changed = HashSet::new();
        narrow::assigned(body, &mut changed);
        let checked_body = self.block(body);
        self.narrowed = narrow::without(&entry, &changed);
        let binding = catch.binding.as_ref().map(|(id, name)| {
            self.variables.insert(*id, Type::Error);
            name.clone()
        });
        let handler = self.block(&catch.body);
        narrow::assigned(&catch.body, &mut changed);
        self.narrowed = narrow::without(&entry, &changed);
        Some(typed::StmtKind::Try {
            body: checked_body,
            binding,
            handler,
        })
    }
}
