//! `for ... of`.

use crate::generator::{Generator, LoopLabels};
use crate::names::rust_name;
use crate::statements::continues_in_switch;
use tsrs_checker::typed::{Expr, Stmt, Type};

impl Generator {
    pub(crate) fn for_of(
        &mut self,
        name: &str,
        mutable: bool,
        shared: bool,
        iterable: &Expr,
        body: &[Stmt],
    ) {
        let mutable = if mutable { "mut " } else { "" };
        let iterable_type = iterable.ty.clone();
        let iterable = self.borrowed(iterable);
        // Inside a `switch`, `continue` may have to name this loop.
        let label = continues_in_switch(body).then(|| {
            self.loop_count += 1;
            format!("'loop{}", self.loop_count)
        });
        let before = label
            .as_ref()
            .map_or(String::new(), |label| format!("{label}: "));
        self.line(&format!(
            "{before}for {mutable}{} in {iterable}.iter() {{",
            rust_name(name)
        ));
        // Otherwise `break` and `continue` mean the same as in the source.
        self.loops.push(LoopLabels {
            on_break: None,
            on_continue: label.map(|label| format!("continue {label};")),
        });
        if shared {
            // A new cell each time around.
            let ty = match &iterable_type {
                Type::Array(element) | Type::Set(element) => (**element).clone(),
                // Going through a string gives strings.
                other => other.clone(),
            };
            let (ty, cell) = self.cell(&ty);
            let name = rust_name(name);
            self.depth += 1;
            self.line(&format!("let {name}: {ty} = Rc::new({cell}::new({name}));"));
            self.depth -= 1;
        }
        self.block(body);
        self.loops.pop();
        self.line("}");
    }
}
