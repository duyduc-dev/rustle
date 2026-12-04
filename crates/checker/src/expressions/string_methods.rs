//! The methods of strings.

use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, StringMethod};
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::{self, Pos, Type};

const METHODS: &str = "strings support `slice`, `substring`, `substr`, `charAt`, `at`, `indexOf`, \
     `lastIndexOf`, `includes`, `startsWith`, `endsWith`, `split`, `trim`, `trimStart`, \
     `trimEnd`, `toUpperCase`, `toLowerCase`, `toLocaleUpperCase`, `toLocaleLowerCase`, `replace`, `replaceAll`, `repeat`, `padStart`, \
     `padEnd`, `charCodeAt`, `localeCompare`, `match` and `search` so far";

/// What an argument must be.
#[derive(Clone, Copy)]
enum Takes {
    Text,
    Number,
}

/// A method, what it takes, how many of those must be given, and what it gives.
type Signature = (StringMethod, &'static [Takes], usize, Type);

fn signature(name: &str) -> Option<Signature> {
    use StringMethod as Method;
    use Takes::{Number, Text};
    let search = |method, ty| (method, &[Text, Number][..], 1, ty);
    let plain = |method| (method, &[][..], 0, Type::String);
    let pad = |method| (method, &[Number, Text][..], 1, Type::String);
    Some(match name {
        "indexOf" => search(Method::IndexOf, Type::I32),
        "includes" => search(Method::Includes, Type::Boolean),
        "startsWith" => search(Method::StartsWith, Type::Boolean),
        "endsWith" => search(Method::EndsWith, Type::Boolean),
        "split" => (
            Method::Split,
            &[Text, Number][..],
            1,
            Type::Array(Box::new(Type::String), Access::Full),
        ),
        "trim" => plain(Method::Trim),
        "trimStart" => plain(Method::TrimStart),
        "trimEnd" => plain(Method::TrimEnd),
        "toUpperCase" => plain(Method::ToUpperCase),
        "toLowerCase" => plain(Method::ToLowerCase),
        // Without a locale, as `toUpperCase`.
        "toLocaleUpperCase" => plain(Method::ToUpperCase),
        "toLocaleLowerCase" => plain(Method::ToLowerCase),
        "replace" => (Method::Replace, &[Text, Text][..], 2, Type::String),
        "replaceAll" => (Method::ReplaceAll, &[Text, Text][..], 2, Type::String),
        "repeat" => (Method::Repeat, &[Number][..], 1, Type::String),
        "padStart" => pad(Method::PadStart),
        "padEnd" => pad(Method::PadEnd),
        "charCodeAt" => (Method::CharCodeAt, &[Number][..], 1, Type::Number),
        "localeCompare" => (Method::LocaleCompare, &[Text][..], 1, Type::Number),
        "charAt" => (Method::CharAt, &[Number][..], 1, Type::String),
        "substring" => (Method::Substring, &[Number, Number][..], 1, Type::String),
        "substr" => (Method::Substr, &[Number, Number][..], 1, Type::String),
        "lastIndexOf" => search(Method::LastIndexOf, Type::I32),
        // Only with a regular expression; `string_regexp_call` handles those.
        "match" | "search" => return None,
        _ => return None,
    })
}

/// Is this the name of a method of strings?
pub(crate) fn is_string_method(name: &str) -> bool {
    matches!(name, "slice" | "at" | "codePointAt" | "concat") || signature(name).is_some()
}

impl Checker {
    pub(crate) fn string_method(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if let Some(result) = self.string_regexp_call(pos, &object, name, args) {
            return result;
        }
        // `a.concat(b, c)` is `a + b + c`, with texts only.
        if name == "concat" {
            let mut parts = vec![object];
            let checked: Vec<Option<typed::Expr>> = args
                .iter()
                .map(|arg| self.expect(arg, &Type::String))
                .collect();
            for part in checked {
                parts.push(part?);
            }
            return Some(crate::expressions::concat(parts));
        }
        let Some((method, takes, required, ty)) = signature(name) else {
            let message = format!("method `{name}` is not supported on `string`");
            return self.fail_with_help(pos, message, METHODS);
        };
        self.argument_range(pos, name, args.len(), required, takes.len())?;
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .zip(takes)
            .map(|(arg, takes)| match takes {
                Takes::Text => self.expect(arg, &Type::String),
                Takes::Number => self.any_number(arg),
            })
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::StringCall {
                object: Box::new(object),
                method,
                args,
            },
        })
    }

    /// An `i32` or a `number`, kept as it is: the runtime accepts both.
    pub(crate) fn any_number(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(expr, None)?;
        if !is_numeric(&checked.ty) {
            let found = type_name(&checked.ty);
            return self.fail(expr.pos, format!("expected `number`, found `{found}`"));
        }
        Some(checked)
    }
}
