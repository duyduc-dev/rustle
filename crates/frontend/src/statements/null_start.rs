//! `let a = null;` with no type written: TS gives `a` the type of what is assigned
//! to it later, in the same scope (`tsc` reports a use in another function). Here
//! the type is `T | null` (or `T | undefined`) when the first assignment writes a
//! number, text or boolean; when several kinds are assigned, it is their union.

use crate::ast::{Annotation, Nothing, Type};
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, BindingPattern, Expression, Statement};
use oxc_ast_visit::Visit;
use oxc_syntax::scope::ScopeFlags;

impl Lowerer {
    /// For each `let name = null;` among these statements, finds its type.
    /// Called once for each list of statements, before they are lowered.
    pub(crate) fn find_null_starts(&mut self, statements: &[Statement]) {
        for statement in statements {
            let Statement::VariableDeclaration(declaration) = statement else {
                continue;
            };
            for declarator in &declaration.declarations {
                let (BindingPattern::BindingIdentifier(id), Some(init)) =
                    (&declarator.id, &declarator.init)
                else {
                    continue;
                };
                let nothing = match init {
                    Expression::NullLiteral(_) => Nothing::Null,
                    Expression::Identifier(name) if name.name == "undefined" => Nothing::Undefined,
                    _ => continue,
                };
                if declarator.type_annotation.is_some() {
                    continue;
                }
                let mut search = Search {
                    name: id.name.as_str(),
                    found: Vec::new(),
                    empties: vec![nothing],
                    inside: 0,
                    assigned: false,
                };
                for statement in statements {
                    search.visit_statement(statement);
                }
                // With nothing assigned at all, as in TS the variable stays empty: a
                // placeholder type that nothing else matches.
                let ty = match (search.found.len(), search.assigned) {
                    (0, false) => Type::Void,
                    (0, true) => continue,
                    (1, _) => search.found.remove(0),
                    // Sorted as a written union is, so that equal unions are equal.
                    _ => Type::Union(search.found),
                };
                // `null` and `undefined` both written: a value may be either.
                let nothing = match search.empties.as_slice() {
                    [first, rest @ ..] if rest.iter().all(|other| other == first) => *first,
                    _ => Nothing::Both,
                };
                let ty = Type::Nullable(Box::new(ty), nothing);
                self.null_starts
                    .insert((self.current, declarator.span.start), ty);
            }
        }
    }

    /// The written type for this declarator, if `find_null_starts` found one.
    pub(crate) fn null_start(&self, declarator: &js::VariableDeclarator) -> Option<Annotation> {
        let found = self.null_starts.get(&(self.current, declarator.span.start));
        found.map(|ty| Annotation::Written(ty.clone()))
    }
}

/// The type of an expression that says it by its shape alone: no variable or call
/// is looked up here, since the checker has not seen them yet.
pub(crate) fn plain_type(expr: &Expression) -> Option<Type> {
    use js::{BinaryOperator as B, UnaryOperator as U};
    match expr {
        Expression::NumericLiteral(_) => Some(Type::Number),
        Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => Some(Type::String),
        Expression::BooleanLiteral(_) => Some(Type::Boolean),
        Expression::ParenthesizedExpression(inner) => plain_type(&inner.expression),
        Expression::UnaryExpression(unary) => match unary.operator {
            U::UnaryNegation | U::UnaryPlus | U::BitwiseNot => Some(Type::Number),
            U::LogicalNot => Some(Type::Boolean),
            _ => None,
        },
        Expression::BinaryExpression(binary) => match binary.operator {
            B::Subtraction
            | B::Multiplication
            | B::Division
            | B::Remainder
            | B::Exponential
            | B::BitwiseAnd
            | B::BitwiseOR
            | B::BitwiseXOR
            | B::ShiftLeft
            | B::ShiftRight
            | B::ShiftRightZeroFill => Some(Type::Number),
            B::LessThan
            | B::LessEqualThan
            | B::GreaterThan
            | B::GreaterEqualThan
            | B::Equality
            | B::Inequality
            | B::StrictEquality
            | B::StrictInequality
            | B::In
            | B::Instanceof => Some(Type::Boolean),
            // A text on either side makes a text; two numbers make a number.
            B::Addition => match (plain_type(&binary.left), plain_type(&binary.right)) {
                (Some(Type::String), _) | (_, Some(Type::String)) => Some(Type::String),
                (Some(Type::Number), Some(Type::Number)) => Some(Type::Number),
                _ => None,
            },
        },
        _ => None,
    }
}

/// The literal assignments `name = ...`, not looking inside other functions.
struct Search<'n> {
    name: &'n str,
    /// The kinds assigned, each once, in the order a union has them.
    found: Vec<Type>,
    /// How many functions deep the search is.
    inside: usize,
    /// The empty values the variable starts as, and is assigned.
    empties: Vec<Nothing>,
    /// Is it assigned, by `+=` or from another function or with a value whose
    /// type is not told by its shape?
    assigned: bool,
}

impl<'a> Visit<'a> for Search<'_> {
    fn visit_assignment_expression(&mut self, assignment: &js::AssignmentExpression<'a>) {
        let own = matches!(
            &assignment.left,
            js::AssignmentTarget::AssignmentTargetIdentifier(id) if id.name == self.name
        );
        if own && self.inside == 0 && assignment.operator.is_assign() {
            match (&assignment.right, plain_type(&assignment.right)) {
                (Expression::NullLiteral(_), _) => self.empties.push(Nothing::Null),
                (Expression::Identifier(name), _) if name.name == "undefined" => {
                    self.empties.push(Nothing::Undefined);
                }
                (_, Some(ty)) => {
                    if !self.found.contains(&ty) {
                        self.found.push(ty);
                        self.found.sort_by_key(|ty| match ty {
                            Type::Number => 0,
                            Type::String => 1,
                            _ => 2,
                        });
                    }
                }
                (_, None) => self.assigned = true,
            }
        } else if own {
            self.assigned = true;
        }
        oxc_ast_visit::walk::walk_assignment_expression(self, assignment);
    }

    // A function is its own scope: `tsc` does not carry the type into it, so an
    // assignment there is seen (`assigned`) but gives no type.
    fn visit_function(&mut self, function: &js::Function<'a>, flags: ScopeFlags) {
        self.inside += 1;
        oxc_ast_visit::walk::walk_function(self, function, flags);
        self.inside -= 1;
    }

    fn visit_arrow_function_expression(&mut self, arrow: &js::ArrowFunctionExpression<'a>) {
        self.inside += 1;
        oxc_ast_visit::walk::walk_arrow_function_expression(self, arrow);
        self.inside -= 1;
    }

    fn visit_class(&mut self, class: &js::Class<'a>) {
        self.inside += 1;
        oxc_ast_visit::walk::walk_class(self, class);
        self.inside -= 1;
    }
}
