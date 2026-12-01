//! Destructuring: `const { a, b }: T = value`, and the patterns of
//! `for ... of`.

use crate::ast::Annotation;
use crate::ast::BindingId;
use crate::ast::{Expr, ExprKind, Stmt, StmtKind, Type};
use crate::lower::{Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern, PropertyKey};
use oxc_span::GetSpan;

/// The names a pattern declares, in order. Patterns that tsrs does not support
/// declare none, and are rejected where they are lowered.
pub(crate) fn bound_names<'a, 'b>(
    pattern: &'b BindingPattern<'a>,
) -> Vec<&'b js::BindingIdentifier<'a>> {
    let plain = |pattern: &'b BindingPattern<'a>| match pattern {
        BindingPattern::BindingIdentifier(id) => Some(&**id),
        _ => None,
    };
    match pattern {
        BindingPattern::BindingIdentifier(id) => vec![&**id],
        BindingPattern::ObjectPattern(object) => object
            .properties
            .iter()
            .filter_map(|property| plain(&property.value))
            .collect(),
        BindingPattern::ArrayPattern(array) => array
            .elements
            .iter()
            .filter_map(|element| plain(element.as_ref()?))
            .collect(),
        BindingPattern::AssignmentPattern(_) => Vec::new(),
    }
}

impl Lowerer {
    /// `const { a, b: c }: T = init;`: the value is held under a name of its own,
    /// and each name takes its property.
    pub(crate) fn destructured(
        &mut self,
        declarator: &js::VariableDeclarator,
        object: &js::ObjectPattern,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let Some(annotation) = &declarator.type_annotation else {
            return Err(self.error(
                declarator.span,
                "a destructuring needs a type annotation, as in `const { a }: T = value`",
            ));
        };
        let ty: Type = self.value_type(&annotation.type_annotation)?;
        let Some(init) = &declarator.init else {
            return Err(self.error(declarator.span, "a destructuring needs a value"));
        };
        let value = self.expression(init)?;
        let pos = self.position(declarator.span);
        let id = self.next_id;
        self.next_id += 1;
        // Source names may not start with `__`.
        let source = format!("__source{id}");
        out.push(Stmt {
            pos,
            kind: StmtKind::Let {
                id,
                name: source.clone(),
                ty: Annotation::Written(ty),
                value,
            },
        });
        let source = Expr {
            pos,
            kind: ExprKind::Variable { id, name: source },
        };
        self.parts(object, &source, out)
    }

    /// `({ a, b: c }: T)`: the argument is held under a name of its own, and
    /// each name takes its property as the function starts, which `first` does.
    /// Returns the id and name of what holds the argument.
    pub(crate) fn destructured_param(
        &mut self,
        param: &js::FormalParameter,
        first: &mut Vec<Stmt>,
    ) -> Lowered<(BindingId, String)> {
        let BindingPattern::ObjectPattern(object) = &param.pattern else {
            unreachable!("the caller has seen it");
        };
        for id in bound_names(&param.pattern) {
            self.declare(id.name.as_str(), false, id.span)?;
        }
        let id = self.next_id;
        self.next_id += 1;
        // Source names may not start with `__`.
        let name = format!("__param{id}");
        let source = Expr {
            pos: self.position(param.span),
            kind: ExprKind::Variable {
                id,
                name: name.clone(),
            },
        };
        self.parts(object, &source, first)?;
        Ok((id, name))
    }

    /// Gives each name of the pattern its property of `source`.
    pub(crate) fn parts(
        &mut self,
        object: &js::ObjectPattern,
        source: &Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        if let Some(rest) = &object.rest {
            return Err(self.error(rest.span, "`...` is not supported in a destructuring"));
        }
        for property in &object.properties {
            let PropertyKey::StaticIdentifier(key) = &property.key else {
                return Err(self.error(property.span, "property names must be plain names"));
            };
            let BindingPattern::BindingIdentifier(id) = &property.value else {
                return Err(self.error(
                    property.value.span(),
                    "defaults and nested patterns are not supported in a destructuring",
                ));
            };
            let name = id.name.as_str();
            self.mark_initialized(name);
            let binding = self.variable(name, id.span)?;
            let pos = self.position(property.span);
            let (object, variable) = match &source.kind {
                ExprKind::Variable { id, name } => (*id, name.clone()),
                _ => unreachable!("the source is a variable"),
            };
            let value = Expr {
                pos,
                kind: ExprKind::Member {
                    object: Box::new(Expr {
                        pos,
                        kind: ExprKind::Variable {
                            id: object,
                            name: variable,
                        },
                    }),
                    property: key.name.to_string(),
                },
            };
            out.push(Stmt {
                pos,
                kind: StmtKind::Part {
                    id: binding.id,
                    name: name.to_string(),
                    value,
                },
            });
        }
        Ok(())
    }
}
