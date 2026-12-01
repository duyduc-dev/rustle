//! `value as T` and `value as const`.

use crate::ast::ExprKind;
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast as js;

impl Lowerer {
    pub(crate) fn assertion(&mut self, node: &js::TSAsExpression) -> Lowered<ExprKind> {
        let value = Box::new(self.expression(&node.expression)?);
        // `const` is written where a type would be.
        let constant = matches!(&node.type_annotation, js::TSType::TSTypeReference(reference)
            if matches!(&reference.type_name, js::TSTypeName::IdentifierReference(id)
                if id.name == "const"));
        if constant {
            return Ok(ExprKind::AsConst(value));
        }
        Ok(ExprKind::As {
            value,
            ty: self.value_type(&node.type_annotation)?,
        })
    }
}
