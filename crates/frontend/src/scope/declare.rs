//! Declaring names.

use crate::ast::BindingId;
use crate::lower::Binding;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, BindingPattern, Statement, VariableDeclarationKind};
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
        for statement in statements {
            if let Statement::VariableDeclaration(declaration) = statement {
                self.predeclare(declaration)?;
            }
        }
        Ok(())
    }

    pub(crate) fn predeclare(&mut self, declaration: &js::VariableDeclaration) -> Lowered<()> {
        let is_const = declaration.kind == VariableDeclarationKind::Const;
        for declarator in &declaration.declarations {
            if let BindingPattern::BindingIdentifier(id) = &declarator.id {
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
