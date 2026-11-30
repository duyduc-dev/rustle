//! The helper functions at the end of a generated file.

use crate::generator::Generator;
use crate::helpers::{
    DIV, EXACT_I32, LOCALE_COMPARE, ONE_OF, REM, SAME, STACK_CHECK, STR_FROM_JS, STR_TO_JS, THROW,
    TO_I32,
};
use crate::needs::Need;

impl Generator {
    /// Writes the helpers that the code written so far calls.
    pub(crate) fn helper_functions(&mut self) {
        let helpers = [
            (self.has(Need::ToI32), TO_I32),
            (self.has(Need::ExactI32), EXACT_I32),
            (self.has(Need::Div), DIV),
            (self.has(Need::Rem), REM),
            (!self.recursive.is_empty(), STACK_CHECK),
            (self.has(Need::Same), SAME),
            (self.has(Need::StrFromJs), STR_FROM_JS),
            (self.has(Need::StrToJs), STR_TO_JS),
            (self.has(Need::OneOf), ONE_OF),
            (self.has(Need::LocaleCompare), LOCALE_COMPARE),
            (self.has(Need::Throw), THROW),
        ];
        for (used, text) in helpers {
            if used {
                self.out.push_str(text);
            }
        }
        for text in &self.math_helpers {
            self.out.push_str(text);
        }
    }
}
