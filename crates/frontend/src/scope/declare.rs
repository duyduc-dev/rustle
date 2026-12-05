//! Declaring names.

use crate::ast::BindingId;
use crate::lower::Binding;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use crate::statements::bound_names;
use oxc_ast::ast::{self as js, Statement, VariableDeclarationKind};
use oxc_span::Span;

impl Lowerer {
    /// Adds a name to the innermost scope, not yet initialized.
    pub(crate) fn declare(&mut self, name: &str, is_const: bool, span: Span) -> Lowered<BindingId> {
        self.check_name(name, span)?;
        let id = self.next_id;
        self.next_id += 1;
        let binding = Binding {
            id,
            is_const,
            initialized: false,
        };
        let scope = self.scopes.last_mut().expect("there is always a scope");
        if scope.insert(name.to_string(), binding).is_some() {
            return Err(self.error(span, format!("`{name}` is already declared in this scope")));
        }
        Ok(id)
    }

    /// In JS a `let` covers its whole block, even the lines above it. Declaring
    /// every name up front lets us reject early uses, instead of letting Rust
    /// silently pick up an outer variable with the same name.
    pub(crate) fn predeclare_all(&mut self, statements: &[Statement]) -> Lowered<()> {
        self.find_null_starts(statements);
        for statement in statements {
            if let Statement::VariableDeclaration(declaration) = statement {
                self.predeclare(declaration)?;
            }
            // A local function is there from its declaration on: until then a use of
            // its name is an early use.
            if let Statement::FunctionDeclaration(node) = statement
                && let Some(id) = &node.id
            {
                self.declare(id.name.as_str(), false, id.span)?;
            }
        }
        self.find_weak_locals(statements);
        Ok(())
    }

    pub(crate) fn predeclare(&mut self, declaration: &js::VariableDeclaration) -> Lowered<()> {
        let is_const = declaration.kind == VariableDeclarationKind::Const;
        for declarator in &declaration.declarations {
            for id in bound_names(&declarator.id) {
                self.declare(id.name.as_str(), is_const, id.span)?;
            }
        }
        Ok(())
    }

    pub(crate) fn mark_initialized(&mut self, name: &str) {
        if let Some(binding) = self.scopes.last_mut().and_then(|s| s.get_mut(name)) {
            binding.initialized = true;
        }
    }
}
