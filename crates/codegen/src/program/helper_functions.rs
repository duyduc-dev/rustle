//! The helper functions at the end of a generated file.

use crate::generator::Generator;
use crate::helpers::{
    DIV, EXACT_I32, JS_BOOLEAN, JS_ERROR, JS_NUMBER, ONE_OF, REM, RETHROW, SAME, STACK_CHECK,
    THROW, TO_I32, WHOLE_REM,
};
use crate::needs::Need;

impl Generator {
    /// Writes the helpers that the code written so far calls.
    pub(crate) fn helper_functions(&mut self) {
        let helpers = [
            (self.has(Need::ToI32), TO_I32),
            (self.has(Need::ExactI32), EXACT_I32),
            (self.has(Need::JsNumber), JS_NUMBER),
            (self.has(Need::JsBoolean), JS_BOOLEAN),
            (self.has(Need::Div), DIV),
            (self.has(Need::Rem), REM),
            (self.has(Need::WholeRem), WHOLE_REM),
            (!self.recursive.is_empty(), STACK_CHECK),
            (self.has(Need::Same), SAME),
            (self.has(Need::OneOf), ONE_OF),
            (self.has(Need::Throw), THROW),
            (self.has(Need::Rethrow), RETHROW),
            (self.has(Need::JsError), JS_ERROR),
        ];
        for (used, text) in helpers {
            if used {
                self.out.push_str(text);
            }
        }
        for text in &self.math_helpers {
            self.out.push_str(text);
        }
        self.enum_name_functions();
        self.cast_functions();
    }
}
