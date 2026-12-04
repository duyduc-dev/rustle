//! Arrow functions.

use crate::ast::Arrow;
use crate::ast::BindingId;
use crate::ast::ExprKind;
use crate::ast::Param;
use crate::ast::Stmt;
use crate::ast::Type;
use crate::lower::Body;
use crate::lower::Closure;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js};
use oxc_span::Span;
use std::collections::{HashMap, HashSet};

impl Lowerer {
    pub(crate) fn arrow(&mut self, node: &js::ArrowFunctionExpression) -> Lowered<ExprKind> {
        let return_type = self.arrow_return_type(node)?;
        self.closure_of(&node.params, return_type, Body::of(&node.body), node.span)
    }

    /// A function written where a value is wanted, with these parts.
    pub(crate) fn closure_of(
        &mut self,
        written: &js::FormalParameters,
        return_type: Option<Type>,
        body: Body,
        span: Span,
    ) -> Lowered<ExprKind> {
        if let Some(rest) = &written.rest {
            return Err(self.error(rest.span, "rest parameters are not supported"));
        }
        let concise = matches!(body, Body::Value(_));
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
        let outer_labels = std::mem::take(&mut self.labels);
        let outer_tries = std::mem::take(&mut self.try_bases);
        let outer_switches = std::mem::take(&mut self.switch_depth);
        let inside = self.arrow_inside(written, body, return_type.as_ref());
        // Restored even after an error, so lowering can carry on.
        self.loop_depth = outer_loops;
        self.labels = outer_labels;
        self.try_bases = outer_tries;
        self.switch_depth = outer_switches;
        let closure = self.closures.pop().expect("pushed above");
        self.scopes.truncate(closure.first_scope);
        let (params, statements, untyped) = inside?;
        Ok(ExprKind::Arrow(Box::new(Arrow {
            id,
            params,
            untyped,
            return_type,
            concise,
            body: statements,
            captures: closure.captures,
            uses_this: closure.uses_this,
            weak_self: None,
            pos: self.position(span),
        })))
    }

    /// The return type an arrow function writes, if it does, after checking
    /// that it is one tsrs supports.
    pub(crate) fn arrow_return_type(
        &mut self,
        node: &js::ArrowFunctionExpression,
    ) -> Lowered<Option<Type>> {
        if node.r#async {
            return Err(self.error(node.span, "async functions are not supported yet"));
        }
        if node.type_parameters.is_some() {
            return Err(self.error(node.span, "generic functions are not supported yet"));
        }
        self.arrow_return(node)
    }

    /// The return type an arrow function writes, if it does.
    pub(crate) fn arrow_return(
        &mut self,
        node: &js::ArrowFunctionExpression,
    ) -> Lowered<Option<Type>> {
        if node.r#async {
            return Err(self.error(node.span, "async functions are not supported yet"));
        }
        match &node.return_type {
            Some(annotation) => self.return_type(&annotation.type_annotation).map(Some),
            None => Ok(None),
        }
    }

    /// The parameters and body of an arrow function, and which parameters write
    /// no type.
    pub(crate) fn arrow_inside(
        &mut self,
        written: &js::FormalParameters,
        body_written: Body,
        return_type: Option<&Type>,
    ) -> Lowered<(Vec<Param>, Vec<Stmt>, HashSet<BindingId>)> {
        let mut params = Vec::new();
        let mut body = Vec::new();
        let mut untyped = HashSet::new();
        for param in &written.items {
            params.push(self.param(param, None, &mut body, Some(&mut untyped))?);
        }
        self.function_body(body_written, return_type, &mut body)?;
        Ok((params, body, untyped))
    }
}
