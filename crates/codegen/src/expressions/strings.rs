//! Calls of string methods, which the runtime's `Str` provides.

use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{Expr, StringMethod, Type};

impl Generator {
    pub(crate) fn string_call_text(
        &mut self,
        object: &Expr,
        method: StringMethod,
        args: &[Expr],
    ) -> String {
        let object = self.borrowed(object);
        if method == StringMethod::LocaleCompare {
            return self.locale_compare_text(&object, &args[0]);
        }
        let values: Vec<String> = args
            .iter()
            .map(|arg| match arg.ty {
                Type::String | Type::Text(_) => format!("&{}", self.borrowed(arg)),
                _ => self.whole(arg),
            })
            .collect();
        let name = runtime_name(method, values.len());
        format!("{object}.{name}({})", values.join(", "))
    }

    /// `a.localeCompare(b)`, which JavaScript answers.
    fn locale_compare_text(&mut self, object: &str, other: &Expr) -> String {
        self.need(Need::JsRuntime);
        self.need(Need::Str);
        let other = self.borrowed(other);
        format!("__js::locale_compare(&{object}, &{other})")
    }
}

/// The method of `Str`. Some have a second form for an optional argument.
fn runtime_name(method: StringMethod, count: usize) -> &'static str {
    use StringMethod::*;
    let (short, long) = match method {
        IndexOf => ("index_of", "index_of_from"),
        Includes => ("includes", "includes_from"),
        StartsWith => ("starts_with", "starts_with_at"),
        EndsWith => ("ends_with", "ends_with_at"),
        PadStart => ("pad_start", "pad_start_with"),
        PadEnd => ("pad_end", "pad_end_with"),
        LastIndexOf => ("last_index_of", "last_index_of_from"),
        Substring => ("substring_from", "substring"),
        CharAt => return "char_at",
        At => return "at",
        Split => return "split",
        Trim => return "trim",
        TrimStart => return "trim_start",
        TrimEnd => return "trim_end",
        ToUpperCase => return "to_upper_case",
        ToLowerCase => return "to_lower_case",
        Replace => return "replace",
        ReplaceAll => return "replace_all",
        Repeat => return "repeat",
        CharCodeAt => return "char_code_at",
        LocaleCompare => unreachable!("written as a function"),
        Characters => return "characters",
    };
    if count == 1 { short } else { long }
}
