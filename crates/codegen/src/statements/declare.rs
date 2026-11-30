//! `let` and `const`.

use crate::generator::Generator;
use crate::names::rust_name;
use tsrs_checker::typed::{Expr, Type};

impl Generator {
    pub(crate) fn let_statement(
        &mut self,
        name: &str,
        ty: &Type,
        mutable: bool,
        shared: bool,
        value: &Expr,
    ) {
        let mutable = if mutable { "mut " } else { "" };
        let mut value = self.expression(value);
        let ty = if shared {
            let (ty, cell) = self.cell(ty);
            value = format!("Rc::new({cell}::new({value}))");
            ty
        } else {
            self.type_text(ty)
        };
        self.line(&format!(
            "let {mutable}{}: {ty} = {value};",
            rust_name(name)
        ));
    }
}
