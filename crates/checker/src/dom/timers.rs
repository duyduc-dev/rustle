//! Timers.

use crate::dom::dom;
use crate::state::Checker;
use crate::typed;
use crate::typed::DomOp;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// `setTimeout(callback, ms)` or `setInterval(callback, ms)`, which give a
    /// number to stop the timer with.
    pub(crate) fn set_timer(
        &mut self,
        pos: Pos,
        repeats: bool,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let name = if repeats { "setInterval" } else { "setTimeout" };
        self.argument_range(pos, name, args.len(), 1, 2)?;
        let callback = Type::Function {
            params: Vec::new(),
            returns: Box::new(Type::Void),
        };
        let callback = self.expect(&args[0], &callback);
        let delay = match args.get(1) {
            Some(delay) => Some(self.any_number(delay)?),
            None => None,
        };
        let values = [callback?].into_iter().chain(delay).collect();
        Some(dom(DomOp::SetTimer { repeats }, Type::Number, values))
    }

    /// `clearTimeout(id)` or `clearInterval(id)`
    pub(crate) fn clear_timer(
        &mut self,
        pos: Pos,
        repeats: bool,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let name = if repeats {
            "clearInterval"
        } else {
            "clearTimeout"
        };
        let [id] = args else {
            self.wrong_argument_count(pos, name, 1, args.len());
            return None;
        };
        let id = self.any_number(id)?;
        Some(dom(DomOp::ClearTimer { repeats }, Type::Void, vec![id]))
    }
}
