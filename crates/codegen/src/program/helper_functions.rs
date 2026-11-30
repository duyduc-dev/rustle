//! The helper functions at the end of a generated file.

use crate::generator::Generator;
use crate::helpers::{
    DIV, EXACT_I32, ONE_OF, REM, SAME, STACK_CHECK, STR_FROM_JS, STR_TO_JS, THROW, TO_I32,
};

impl Generator {
    /// Writes the helpers that the code written so far calls.
    pub(crate) fn helper_functions(&mut self) {
        let helpers = [
            (self.uses_to_i32, TO_I32),
            (self.uses_exact_i32, EXACT_I32),
            (self.uses_div, DIV),
            (self.uses_rem, REM),
            (!self.recursive.is_empty(), STACK_CHECK),
            (self.uses_same, SAME),
            (self.uses_str_from_js, STR_FROM_JS),
            (self.uses_str_to_js, STR_TO_JS),
            (self.uses_one_of, ONE_OF),
            (self.uses_throw, THROW),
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
