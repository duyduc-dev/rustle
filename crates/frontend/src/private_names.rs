//! `#name` members become `private name` ones, before anything is lowered.
//!
//! In a class, `#x` means a member that only the class can reach, which is what
//! `private x` means to tsrs. So the tree is changed in place: a `#x` key becomes
//! the key `_x` with `private`, and `object.#x` becomes `object._x`. (Not `x`: a class
//! may have a `#count` and a `get count()` both.)

use oxc_allocator::{Allocator, Box, TakeIn};
use oxc_ast::ast as js;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::{VisitMut, walk_mut};

struct Rewriter<'a> {
    allocator: &'a Allocator,
    ast: AstBuilder<'a>,
}

impl<'a> Rewriter<'a> {
    /// What `#x` is called here: `_x`, apart from a plain `x` (a class may have
    /// both a `#count` and a `get count()`).
    fn mangled(&self, name: &str) -> &'a str {
        self.allocator.alloc_str(&format!("_{name}"))
    }

    /// `object.#x` as `object.x`.
    fn member(
        &self,
        field: Box<'a, js::PrivateFieldExpression<'a>>,
    ) -> Box<'a, js::StaticMemberExpression<'a>> {
        let field = field.unbox();
        let property =
            js::IdentifierName::new(field.field.span, self.mangled(&field.field.name), &self.ast);
        let member = js::StaticMemberExpression::new(
            field.span,
            field.object,
            property,
            field.optional,
            &self.ast,
        );
        Box::new_in(member, &self.ast)
    }

    /// `#x` as `x`, and whether it was one.
    fn key(&self, key: &mut js::PropertyKey<'a>) -> bool {
        let js::PropertyKey::PrivateIdentifier(private) = key else {
            return false;
        };
        let name = js::IdentifierName::boxed(private.span, self.mangled(&private.name), &self.ast);
        *key = js::PropertyKey::StaticIdentifier(name);
        true
    }
}

impl<'a> VisitMut<'a> for Rewriter<'a> {
    fn visit_property_definition(&mut self, it: &mut js::PropertyDefinition<'a>) {
        if self.key(&mut it.key) {
            it.accessibility = Some(js::TSAccessibility::Private);
        }
        walk_mut::walk_property_definition(self, it);
    }

    fn visit_method_definition(&mut self, it: &mut js::MethodDefinition<'a>) {
        if self.key(&mut it.key) {
            it.accessibility = Some(js::TSAccessibility::Private);
        }
        walk_mut::walk_method_definition(self, it);
    }

    fn visit_expression(&mut self, it: &mut js::Expression<'a>) {
        walk_mut::walk_expression(self, it);
        if matches!(it, js::Expression::PrivateFieldExpression(_)) {
            let js::Expression::PrivateFieldExpression(field) = it.take_in(&self.ast) else {
                unreachable!("just checked");
            };
            *it = js::Expression::StaticMemberExpression(self.member(field));
        }
    }

    fn visit_assignment_target(&mut self, it: &mut js::AssignmentTarget<'a>) {
        walk_mut::walk_assignment_target(self, it);
        if matches!(it, js::AssignmentTarget::PrivateFieldExpression(_)) {
            let js::AssignmentTarget::PrivateFieldExpression(field) = it.take_in(&self.ast) else {
                unreachable!("just checked");
            };
            *it = js::AssignmentTarget::StaticMemberExpression(self.member(field));
        }
    }

    fn visit_simple_assignment_target(&mut self, it: &mut js::SimpleAssignmentTarget<'a>) {
        walk_mut::walk_simple_assignment_target(self, it);
        if matches!(it, js::SimpleAssignmentTarget::PrivateFieldExpression(_)) {
            let js::SimpleAssignmentTarget::PrivateFieldExpression(field) = it.take_in(&self.ast)
            else {
                unreachable!("just checked");
            };
            *it = js::SimpleAssignmentTarget::StaticMemberExpression(self.member(field));
        }
    }
}

/// Turns the `#name` members of a file into `private` ones.
pub(crate) fn rewrite<'a>(allocator: &'a Allocator, program: &mut js::Program<'a>) {
    let ast = AstBuilder::new(allocator);
    Rewriter { allocator, ast }.visit_program(program);
}
