//! Which class extends which, found before any class is lowered.

use crate::ast::TypeKind;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;

impl Lowerer {
    /// Records the base of each class of the current file that `extends` one, and
    /// makes each base an interface, as those that extend it see it.
    pub(crate) fn register_heritage(&mut self, classes: &[&js::Class]) -> Lowered<()> {
        let mut found = Vec::new();
        for class in classes {
            let id = class.id.as_ref().expect("checked when registered");
            // An abstract class is always seen through its interface.
            if class.r#abstract {
                let own = self.own_name(id.name.as_str());
                self.abstract_classes.insert(own.clone());
                self.bases.insert(own);
            }
            let Some(heritage) = &class.heritage else {
                continue;
            };
            let child = self.own_name(id.name.as_str());
            if class.type_parameters.is_some() {
                return Err(self.error(class.span, "a generic class cannot extend yet"));
            }
            let Expression::Identifier(base) = &heritage.expression else {
                return Err(self.error(
                    heritage.expression.span(),
                    "`extends` needs the name of a class",
                ));
            };
            let written = base.name.as_str();
            // `Error` and its two kinds, unless the program declares its own.
            if crate::types::ERRORS.contains(&written) && self.type_named(written).is_none() {
                if heritage.type_arguments.is_some() {
                    return Err(self.error(class.span, "`Error` is not generic"));
                }
                self.error_classes.insert(child, written.to_string());
                continue;
            }
            let Some(parent) = self.type_named(written).map(str::to_string) else {
                return Err(self.error(base.span, format!("cannot find type `{written}`")));
            };
            if heritage.type_arguments.is_some() || self.generic_types.contains_key(&parent) {
                let message = "extending a generic class is not supported yet";
                return Err(self.error(class.span, message));
            }
            let is_interface = self.types.get(&parent) == Some(&TypeKind::Interface);
            if is_interface && !self.bases.contains(&parent) {
                let message = format!("`{written}` is an interface: a class `implements` it");
                return Err(self.error(base.span, message));
            }
            if self.statics.keys().any(|(owner, _)| *owner == parent) {
                let message = "a class with `static` members cannot be extended yet";
                return Err(self.error(base.span, message));
            }
            self.superclass.insert(child.clone(), parent.clone());
            found.push((child, class.span, id.name.to_string(), written.to_string()));
            self.bases.insert(parent);
        }
        for (child, span, written, base) in found {
            if self
                .error_classes
                .contains_key(self.superclass[&child].as_str())
            {
                let message = format!(
                    "class `{written}` cannot extend `{base}`: extending a class that extends \
                     `Error` is not supported yet"
                );
                return Err(self.error(span, message));
            }
            let mut at = &child;
            while let Some(parent) = self.superclass.get(at) {
                if *parent == child {
                    let message = format!("class `{written}` extends itself");
                    return Err(self.error(span, message));
                }
                at = parent;
            }
        }
        for base in &self.bases {
            self.types.insert(base.clone(), TypeKind::Interface);
        }
        Ok(())
    }
}
