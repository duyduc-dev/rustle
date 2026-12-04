//! A `function` declared inside a function.
//!
//! It is written as a variable that holds a closure: `let g = <stops>; g = (...) => {
//! ... }`. The variable is declared before the closure is made, so that the body
//! may call `g`, which is how it calls itself. It sees the variables above it, as
//! any closure does. It is only there from its declaration on: JavaScript lifts a
//! function to the top of its block, which tsrs does not.

use crate::ast::{Annotation, AssignOp, Stmt, StmtKind, Type};
use crate::lower::{Body, Lowered, Lowerer};
use oxc_ast::ast as js;
use oxc_ast_visit::Visit;

impl Lowerer {
    pub(crate) fn nested_function(
        &mut self,
        node: &js::Function,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let unsupported = if node.r#async {
            Some("async functions are not supported yet")
        } else if node.generator {
            Some("generator functions are not supported")
        } else if node.type_parameters.is_some() {
            Some("a generic function inside a function is not supported yet")
        } else if node.this_param.is_some() {
            Some("`this` parameters are not supported")
        } else {
            None
        };
        if let Some(message) = unsupported {
            return Err(self.error(node.span, message));
        }
        let Some(id) = &node.id else {
            return Err(self.error(node.span, "a function needs a name"));
        };
        let name = id.name.as_str();
        let Some(body) = &node.body else {
            let message = format!("function `{name}` needs a body");
            return Err(self.error(node.span, message));
        };
        let Some(annotation) = &node.return_type else {
            let message = format!("function `{name}` needs a return type annotation");
            return Err(self.error(node.span, message));
        };
        let returns = self.return_type(&annotation.type_annotation)?;
        let mut params = Vec::new();
        for param in &node.params.items {
            let Some(written) = &param.type_annotation else {
                let message = "a parameter of a function needs a type";
                return Err(self.error(param.span, message));
            };
            params.push(self.value_type(&written.type_annotation)?);
        }
        let ty = Type::Function {
            params,
            returns: Box::new(returns.clone()),
        };
        let pos = self.position(node.span);
        let binding = match self.scopes.last().and_then(|scope| scope.get(name)) {
            Some(binding) => binding.id,
            None => self.declare(name, false, id.span)?,
        };
        self.mark_initialized(name);
        // What the variable holds until the function is reached.
        let placeholder = self.closure_of(
            &node.params,
            Some(returns.clone()),
            Body::Placeholder,
            node.span,
        )?;
        out.push(Stmt {
            pos,
            kind: StmtKind::Let {
                id: binding,
                name: name.to_string(),
                ty: Annotation::Written(ty),
                value: crate::ast::Expr {
                    pos,
                    kind: placeholder,
                },
            },
        });
        let closure = self.closure_of(&node.params, Some(returns), Body::Block(body), node.span)?;
        let value = crate::ast::Expr { pos, kind: closure };
        let assign = self.assignment(name, id.span, AssignOp::Set, value)?;
        out.push(Stmt { pos, kind: assign });
        Ok(())
    }
}

impl Lowerer {
    /// `const f = (k: number): number => ... f(k - 1)`: a variable declared before
    /// the arrow function is made, like a local function.
    pub(crate) fn recursive_arrow(
        &mut self,
        arrow: &js::ArrowFunctionExpression,
        id: &js::BindingIdentifier,
        constant: bool,
        annotation: Annotation,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let name = id.name.as_str();
        let returns = self.arrow_return_type(arrow)?;
        let ty = match annotation {
            Annotation::Written(ty) => ty,
            Annotation::FromValue { .. } => {
                // Nothing else says what type the variable has.
                let mut params = Vec::new();
                for param in &arrow.params.items {
                    let Some(written) = &param.type_annotation else {
                        let message = "a function that calls itself needs the types of its \
                                       parameters and its result";
                        return Err(self.error(param.span, message));
                    };
                    params.push(self.value_type(&written.type_annotation)?);
                }
                let Some(returns) = &returns else {
                    let message = "a function that calls itself needs the type of its result";
                    return Err(self.error(arrow.span, message));
                };
                Type::Function {
                    params,
                    returns: Box::new(returns.clone()),
                }
            }
        };
        let pos = self.position(arrow.span);
        // Declared with the others of its block, but not yet there.
        let Some(binding) = self.scopes.last().and_then(|scope| scope.get(name)) else {
            return Err(self.error(id.span, format!("cannot find `{name}`")));
        };
        let binding = binding.id;
        self.mark_initialized(name);
        let placeholder = self.closure_of(
            &arrow.params,
            returns.clone(),
            Body::Placeholder,
            arrow.span,
        )?;
        out.push(Stmt {
            pos,
            kind: StmtKind::Let {
                id: binding,
                name: name.to_string(),
                ty: Annotation::Written(ty),
                value: crate::ast::Expr {
                    pos,
                    kind: placeholder,
                },
            },
        });
        let closure = self.closure_of(&arrow.params, returns, Body::of(&arrow.body), arrow.span)?;
        // Assigned once, though it is a constant: only this statement may.
        self.set_constant(name, false);
        let value = crate::ast::Expr { pos, kind: closure };
        let assign = self.assignment(name, id.span, AssignOp::Set, value);
        self.set_constant(name, constant);
        out.push(Stmt { pos, kind: assign? });
        Ok(())
    }

    fn set_constant(&mut self, name: &str, constant: bool) {
        if let Some(binding) = self.scopes.last_mut().and_then(|scope| scope.get_mut(name)) {
            binding.is_const = constant;
        }
    }
}

/// Does this arrow function use a variable of its own name?
pub(crate) fn mentions(arrow: &js::ArrowFunctionExpression, name: &str) -> bool {
    struct Finder<'n> {
        name: &'n str,
        found: bool,
    }
    impl<'a> Visit<'a> for Finder<'_> {
        fn visit_identifier_reference(&mut self, it: &js::IdentifierReference<'a>) {
            if it.name == self.name {
                self.found = true;
            }
        }
    }
    let mut finder = Finder { name, found: false };
    finder.visit_arrow_function_expression(arrow);
    finder.found
}
