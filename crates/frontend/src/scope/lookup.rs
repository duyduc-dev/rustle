//! Finding names, and noting what arrow functions capture.

use crate::lower::Binding;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_span::Span;

impl Lowerer {
    pub(crate) fn find(&self, name: &str) -> Option<Binding> {
        self.locate(name).map(|(_, binding)| binding)
    }

    /// The binding of a name, with the position of the scope that declares it.
    pub(crate) fn locate(&self, name: &str) -> Option<(usize, Binding)> {
        self.scopes
            .iter()
            .enumerate()
            .rev()
            .find_map(|(depth, scope)| scope.get(name).map(|binding| (depth, *binding)))
    }

    /// Records that `name` was used. Every arrow function between the use and the
    /// declaration captures it.
    pub(crate) fn note_use(&mut self, name: &str) {
        let Some((depth, binding)) = self.locate(name) else {
            return;
        };
        for closure in &mut self.closures {
            if depth < closure.first_scope {
                self.captured.insert(binding.id);
                if !closure.captures.iter().any(|(id, _)| *id == binding.id) {
                    closure.captures.push((binding.id, name.to_string()));
                }
            }
        }
    }

    /// Looks up a name used as a variable.
    pub(crate) fn variable(&mut self, name: &str, span: Span) -> Lowered<Binding> {
        match self.locate(name) {
            Some((_, binding)) if binding.initialized => {
                self.note_use(name);
                Ok(binding)
            }
            Some((depth, _)) => {
                let error = self.error(span, format!("`{name}` is used before its declaration"));
                let outside = self.closures.last().is_some_and(|c| depth < c.first_scope);
                if outside {
                    return Err(error.with_help(
                        "a local function or an arrow function can use the variables and local \
                         functions above it: move this one up, or declare a top-level function",
                    ));
                }
                Err(error)
            }
            None => Err(self.error(span, format!("cannot find name `{name}`"))),
        }
    }
}
