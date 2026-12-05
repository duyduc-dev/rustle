//! `export default`, which another file takes with `import name from`.

use crate::lower::{Lowered, Lowerer, TopLevel};
use oxc_ast::ast::{self as js, ExportDefaultDeclarationKind as Kind};
use oxc_span::GetSpan;

impl Lowerer {
    /// Records what a file exports as its default: a function or a class with a
    /// name, or a name declared in the file.
    pub(crate) fn default_export<'a, 'b>(
        &mut self,
        node: &'b js::ExportDefaultDeclaration<'a>,
        found: &mut TopLevel<'a, 'b>,
    ) -> Lowered<()> {
        let name = match &node.declaration {
            Kind::FunctionDeclaration(function) => function.id.as_ref().map(|id| id.name),
            Kind::ClassDeclaration(class) => class.id.as_ref().map(|id| id.name),
            Kind::Identifier(id) => Some(id.name),
            _ => {
                let message = "a default export must be a function, a class or a name";
                return Err(self.error(node.span, message));
            }
        };
        if self.in_entry() {
            let message = "a default export cannot be called from JavaScript yet";
            return Err(self
                .error(node.span, message)
                .with_help("write `export function name(...)`"));
        }
        let Some(name) = name else {
            let span = node.declaration.span();
            return Err(self.error(span, "a default export needs a name"));
        };
        if self.file().default_export.is_some() {
            return Err(self.error(node.span, "a file has one default export"));
        }
        self.file_mut().default_export = Some(name.to_string());
        match &node.declaration {
            Kind::FunctionDeclaration(function) => self.declare_function(function, false, found),
            Kind::ClassDeclaration(class) => {
                found.class(class);
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
