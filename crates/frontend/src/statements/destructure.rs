//! Destructuring: `const { a, b } = value`, `const [a, b] = items`, in
//! parameters, and the patterns of `for ... of`.

use crate::ast::{Annotation, BindingId, Expr, ExprKind, Pos, Stmt};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern};
use oxc_span::GetSpan;

/// The names a pattern declares, in order, also those of patterns inside it.
pub(crate) fn bound_names<'a, 'b>(
    pattern: &'b BindingPattern<'a>,
) -> Vec<&'b js::BindingIdentifier<'a>> {
    fn collect<'a, 'b>(
        pattern: &'b BindingPattern<'a>,
        names: &mut Vec<&'b js::BindingIdentifier<'a>>,
    ) {
        match pattern {
            BindingPattern::BindingIdentifier(id) => names.push(id),
            // A default only applies to a name; a pattern with one is rejected
            // where it is lowered.
            BindingPattern::AssignmentPattern(node) => {
                if let BindingPattern::BindingIdentifier(id) = &node.left {
                    names.push(id);
                }
            }
            BindingPattern::ObjectPattern(object) => {
                for property in &object.properties {
                    collect(&property.value, names);
                }
            }
            BindingPattern::ArrayPattern(array) => {
                let rest = array.rest.as_ref().map(|rest| &rest.argument);
                for element in array.elements.iter().flatten().chain(rest) {
                    collect(element, names);
                }
            }
        }
    }
    let mut names = Vec::new();
    collect(pattern, &mut names);
    names
}

impl Lowerer {
    /// `const { a, b: c } = init;` or `const [a, b] = init;`: the value is held
    /// under a name of its own, and each name takes its part.
    pub(crate) fn destructured(
        &mut self,
        declarator: &js::VariableDeclarator,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let ty = match &declarator.type_annotation {
            Some(annotation) => Annotation::Written(self.value_type(&annotation.type_annotation)?),
            None => Annotation::FromValue { constant: true },
        };
        let Some(init) = &declarator.init else {
            return Err(self.error(declarator.span, "a destructuring needs a value"));
        };
        let value = self.expression(init)?;
        let pos = self.position(declarator.span);
        let (source, held) = self.held_value("__source", pos);
        out.push(Stmt {
            pos,
            kind: crate::ast::StmtKind::Let {
                id: held,
                name: source_name(&source),
                ty,
                value,
            },
        });
        self.parts(&declarator.id, &source, out)
    }

    /// `({ a, b: c }: T)`: the argument is held under a name of its own, and
    /// each name takes its part as the function starts, which `first` does.
    /// Returns the id and name of what holds the argument.
    pub(crate) fn destructured_param(
        &mut self,
        param: &js::FormalParameter,
        first: &mut Vec<Stmt>,
    ) -> Lowered<(BindingId, String)> {
        for id in bound_names(&param.pattern) {
            self.declare(id.name.as_str(), false, id.span)?;
        }
        let pos = self.position(param.span);
        let (source, id) = self.held_value("__param", pos);
        self.parts(&param.pattern, &source, first)?;
        Ok((id, source_name(&source)))
    }

    /// A variable of tsrs's own, and the expression that reads it. Source names
    /// may not start with `__`.
    pub(crate) fn held_value(&mut self, prefix: &str, pos: Pos) -> (Expr, BindingId) {
        let id = self.next_id;
        self.next_id += 1;
        let kind = ExprKind::Variable {
            id,
            name: format!("{prefix}{id}"),
        };
        (Expr { pos, kind }, id)
    }

    /// Gives each name of the pattern its part of `source`.
    pub(crate) fn parts(
        &mut self,
        pattern: &BindingPattern,
        source: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        match pattern {
            BindingPattern::ObjectPattern(object) => self.properties_of(object, source, out),
            BindingPattern::ArrayPattern(array) => self.items_of(array, source, out),
            other => Err(self.error(other.span(), "this pattern is not supported")),
        }
    }
}

/// The name of what `held_value` made.
fn source_name(source: &Expr) -> String {
    match &source.kind {
        ExprKind::Variable { name, .. } => name.clone(),
        _ => unreachable!("the source is a variable"),
    }
}
