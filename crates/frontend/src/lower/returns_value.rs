//! Does a function body contain `return value`? Without one, TS infers `void`.

use oxc_ast::ast as js;
use oxc_ast_visit::Visit;
use oxc_syntax::scope::ScopeFlags;

/// `true` if `return <something>` is written in the body itself, not counting
/// the functions, arrow functions and classes inside it.
pub(crate) fn returns_value(body: &js::FunctionBody) -> bool {
    let mut search = Search { found: false };
    search.visit_function_body(body);
    search.found
}

struct Search {
    found: bool,
}

impl<'a> Visit<'a> for Search {
    fn visit_return_statement(&mut self, statement: &js::ReturnStatement<'a>) {
        if statement.argument.is_some() {
            self.found = true;
        }
    }

    // What is written inside another function returns from that one.
    fn visit_function(&mut self, _: &js::Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &js::ArrowFunctionExpression<'a>) {}

    // The methods of a class too.
    fn visit_class(&mut self, _: &js::Class<'a>) {}
}
