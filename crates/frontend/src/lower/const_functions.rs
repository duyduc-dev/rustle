//! `export const name = (x: number): number => ...`, which declares a function,
//! as `export function name(...)` does.

use crate::ast::Function;
use crate::lower::{Body, Head, Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern, Expression, VariableDeclarationKind};
use oxc_span::Span;

/// A name and the arrow function it is given.
pub(crate) type ConstFunction<'a, 'b> = (
    &'b js::BindingIdentifier<'a>,
    &'b js::ArrowFunctionExpression<'a>,
);

/// The functions of a declaration, if each of its parts is one: a `const` that
/// writes no type of its own and is given an arrow function.
pub(crate) fn const_functions<'a, 'b>(
    node: &'b js::VariableDeclaration<'a>,
) -> Option<Vec<ConstFunction<'a, 'b>>> {
    if node.kind != VariableDeclarationKind::Const || node.declare {
        return None;
    }
    node.declarations
        .iter()
        .map(|declarator| {
            let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                return None;
            };
            let Some(Expression::ArrowFunctionExpression(arrow)) = &declarator.init else {
                return None;
            };
            let untyped = declarator.type_annotation.is_none();
            untyped.then_some((&**id, &**arrow))
        })
        .collect()
}

/// Where a `const` function is declared.
pub(crate) struct DeclaredConst {
    pub(crate) file: usize,
    /// Where its declaration ends.
    pub(crate) end: u32,
    /// Its name in the source.
    pub(crate) written: String,
}

impl Lowerer {
    /// Records the functions of a `const` declaration.
    pub(crate) fn declare_consts<'a, 'b>(
        &mut self,
        node: &'b js::VariableDeclaration<'a>,
        functions: Vec<ConstFunction<'a, 'b>>,
        exported: bool,
        found: &mut crate::lower::TopLevel<'a, 'b>,
    ) -> Lowered<()> {
        for (id, arrow) in functions {
            let written = crate::lower::Written::Const(arrow, id.span);
            let name = self.declare_named(id, written, exported, found)?;
            if arrow.type_parameters.is_some() {
                self.generic_functions.insert(name.clone());
            }
            let declared = DeclaredConst {
                file: self.current,
                end: node.span.end,
                written: id.name.to_string(),
            };
            self.const_functions.insert(name, declared);
        }
        Ok(())
    }

    /// Such a function, lowered like any other.
    pub(crate) fn const_function(
        &mut self,
        node: &js::ArrowFunctionExpression,
        name: String,
        exported: bool,
        at: Span,
    ) -> Lowered<Function> {
        // A generic one has the type parameters of a declared function.
        let outer = self.type_params.clone();
        let mut bounds = Vec::new();
        if let Some(declaration) = &node.type_parameters {
            if exported {
                let message = "a generic function cannot be exported to JavaScript";
                return Err(self.error(declaration.span, message));
            }
            let (own, found) = self.parameter_bounds(declaration, true, false)?;
            if node
                .params
                .items
                .iter()
                .any(|param| param.initializer.is_some() || param.optional)
                || node.params.rest.is_some()
            {
                let message = "a generic function cannot have default or rest parameters yet";
                return Err(self.error(node.params.span, message));
            }
            self.type_params = own;
            bounds = found;
        }
        // Others may call it before it is looked at, so it says what it gives.
        let Some(return_type) = self.arrow_return(node)? else {
            return Err(self
                .error(
                    node.span,
                    "this arrow function needs a return type annotation",
                )
                .with_help("write the type after the parameters: `(x: number): number => ...`"));
        };
        let head = Head {
            name,
            exported,
            pos: self.position(at),
            return_type,
        };
        self.in_const_function = Some(head.name.clone());
        let function = self.finish_function(head, &node.params, Body::of(&node.body));
        self.in_const_function = None;
        self.type_params = outer;
        let mut function = function?;
        function.bounds = bounds;
        Ok(function)
    }

    /// Called for each use of a function. Unlike a declared function, a `const`
    /// one does not exist before its line has run, so an initial value that comes
    /// earlier cannot use it. Uses inside functions are noted.
    pub(crate) fn use_function(&mut self, written: &str, function: &str, at: Span) -> Lowered<()> {
        let early = self
            .const_functions
            .get(function)
            .is_some_and(|declared| declared.file == self.current && at.start < declared.end);
        if self.in_initializer && early {
            return Err(self.error(at, format!("`{written}` is used before its declaration")));
        }
        if !self.in_initializer && self.in_const_function.as_deref() != Some(function) {
            self.used_by_others.insert(function.to_string());
        }
        Ok(())
    }
}
