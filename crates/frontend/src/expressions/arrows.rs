//! Arrow functions.

use crate::ast::Arrow;
use crate::ast::ExprKind;
use crate::ast::Param;
use crate::ast::Stmt;
use crate::ast::Type;
use crate::lower::Body;
use crate::lower::Closure;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js};
use std::collections::HashMap;

impl Lowerer {
    pub(crate) fn arrow(&mut self, node: &js::ArrowFunctionExpression) -> Lowered<ExprKind> {
        let return_type = self.arrow_return_type(node)?;
        if let Some(rest) = &node.params.rest {
            return Err(self.error(rest.span, "rest parameters are not supported"));
        }
        let id = self.arrow_count;
        self.arrow_count += 1;
        self.closures.push(Closure {
            first_scope: self.scopes.len(),
            captures: Vec::new(),
            uses_this: false,
        });
        self.scopes.push(HashMap::new());
        // `break` and `continue` cannot leave a function.
        let outer_loops = std::mem::take(&mut self.loop_depth);
        let outer_switches = std::mem::take(&mut self.switch_depth);
        let inside = self.arrow_inside(node, &return_type);
        // Restored even after an error, so lowering can carry on.
        self.loop_depth = outer_loops;
        self.switch_depth = outer_switches;
        let closure = self.closures.pop().expect("pushed above");
        self.scopes.truncate(closure.first_scope);
        let (params, body) = inside?;
        Ok(ExprKind::Arrow(Box::new(Arrow {
            id,
            params,
            return_type,
            body,
            captures: closure.captures,
            uses_this: closure.uses_this,
            pos: self.position(node.span),
        })))
    }

    /// The return type an arrow function must write, after checking that it is
    /// one tsrs supports.
    pub(crate) fn arrow_return_type(
        &mut self,
        node: &js::ArrowFunctionExpression,
    ) -> Lowered<Type> {
        if node.r#async {
            return Err(self.error(node.span, "async functions are not supported yet"));
        }
        if node.type_parameters.is_some() {
            return Err(self.error(node.span, "generic functions are not supported yet"));
        }
        let Some(annotation) = &node.return_type else {
            return Err(self
                .error(
                    node.span,
                    "this arrow function needs a return type annotation",
                )
                .with_help("write the type after the parameters: `(x: number): number => ...`"));
        };
        self.return_type(&annotation.type_annotation)
    }

    /// The parameters and body of an arrow function.
    pub(crate) fn arrow_inside(
        &mut self,
        node: &js::ArrowFunctionExpression,
        return_type: &Type,
    ) -> Lowered<(Vec<Param>, Vec<Stmt>)> {
        let mut params = Vec::new();
        let mut body = Vec::new();
        for param in &node.params.items {
            params.push(self.param(param, None, &mut body)?);
        }
        self.function_body(Body::of(&node.body), return_type, &mut body)?;
        Ok((params, body))
    }
}
