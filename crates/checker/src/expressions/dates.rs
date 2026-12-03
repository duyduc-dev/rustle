//! `Date`: the host's own, with the getters.

use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

const HELP: &str = "a `Date` offers `getTime`, `getFullYear`, `getMonth`, `getDate`, `getDay`, \
     `getHours`, `getMinutes`, `getSeconds`, `getMilliseconds`, their `getUTC...` forms, \
     `getTimezoneOffset`, `toISOString`, `toString`, `toDateString`, `toTimeString`, \
     `toUTCString`, `toLocaleString`, `toLocaleDateString`, `toLocaleTimeString`, `setTime`, and `setFullYear`, `setMonth`, `setDate`, \
     `setHours`, `setMinutes`, `setSeconds`, `setMilliseconds` with their `setUTC...` forms";

/// The setters, by what they set, with the most arguments each takes: `setHours(h, m, s, ms)`.
const SETTERS: [(&str, usize); 7] = [
    ("FullYear", 3),
    ("Month", 2),
    ("Date", 1),
    ("Hours", 4),
    ("Minutes", 3),
    ("Seconds", 2),
    ("Milliseconds", 1),
];

/// How many arguments a setter takes at most, if `name` is one.
fn setter_arguments(name: &str) -> Option<usize> {
    if name == "setTime" {
        return Some(1);
    }
    let rest = name
        .strip_prefix("setUTC")
        .or_else(|| name.strip_prefix("set"))?;
    SETTERS
        .iter()
        .find(|(part, _)| *part == rest)
        .map(|(_, most)| *most)
}

/// Methods that give a `number`, besides the `get` and `getUTC` ones.
const GETTERS: [&str; 8] = [
    "FullYear",
    "Month",
    "Date",
    "Day",
    "Hours",
    "Minutes",
    "Seconds",
    "Milliseconds",
];

fn is_getter(name: &str) -> bool {
    let rest = name
        .strip_prefix("getUTC")
        .or_else(|| name.strip_prefix("get"));
    matches!(name, "getTime" | "valueOf" | "getTimezoneOffset")
        || rest.is_some_and(|rest| GETTERS.contains(&rest))
}

impl Checker {
    /// `new Date()`, `new Date(milliseconds)` or `new Date(text)`.
    pub(crate) fn new_date(&mut self, pos: Pos, arg: Option<&ast::Expr>) -> Option<typed::Expr> {
        let arg = match arg {
            None => None,
            Some(arg) => {
                let value = self.value(arg, None)?;
                let value = match &value.ty {
                    Type::String => value,
                    ty if is_numeric(ty) => self.expect(arg, &Type::Number)?,
                    other => {
                        let found = type_name(other);
                        let message = format!("expected `number` or `string`, found `{found}`");
                        return self.fail(arg.pos, message);
                    }
                };
                Some(Box::new(value))
            }
        };
        let _ = pos;
        Some(typed::Expr {
            ty: Type::Date,
            kind: typed::ExprKind::NewDate(arg),
        })
    }

    /// `new Date(year, month, day, hours, minutes, seconds, milliseconds)`.
    pub(crate) fn new_date_parts(&mut self, parts: &[ast::Expr]) -> Option<typed::Expr> {
        let mut checked = Vec::new();
        for part in parts {
            checked.push(self.expect(part, &Type::Number)?);
        }
        Some(typed::Expr {
            ty: Type::Date,
            kind: typed::ExprKind::NewDateParts(checked),
        })
    }

    /// `Date.UTC(year, month?, ...)` and `Date.parse(text)`.
    pub(crate) fn date_static(
        &mut self,
        pos: Pos,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let (full, wanted, least, most) = if name == "UTC" {
            ("Date.UTC", Type::Number, 1, 7)
        } else {
            ("Date.parse", Type::String, 1, 1)
        };
        self.argument_range(pos, full, args.len(), least, most)?;
        let mut checked = Vec::new();
        for arg in args {
            checked.push(self.expect(arg, &wanted)?);
        }
        Some(typed::Expr {
            ty: Type::Number,
            kind: typed::ExprKind::DateStatic {
                name: name.to_string(),
                args: checked,
            },
        })
    }

    pub(crate) fn date_method(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if let Some(most) = setter_arguments(name) {
            self.argument_range(pos, name, args.len(), 1, most)?;
            let mut checked = Vec::new();
            for arg in args {
                checked.push(self.expect(arg, &Type::Number)?);
            }
            return Some(typed::Expr {
                ty: Type::Number,
                kind: typed::ExprKind::DateSet {
                    date: Box::new(object),
                    name: name.to_string(),
                    args: checked,
                },
            });
        }
        let (ty, most) = match name {
            "toISOString" | "toString" | "toDateString" | "toTimeString" | "toUTCString" => {
                (Type::String, 0)
            }
            // The locale, as `"en-US"`; the options object is not supported.
            "toLocaleString" | "toLocaleDateString" | "toLocaleTimeString" => (Type::String, 1),
            _ if is_getter(name) => (Type::Number, 0),
            _ => {
                let message = format!("method `{name}` is not supported on `Date`");
                return self.fail_with_help(pos, message, HELP);
            }
        };
        self.argument_range(pos, name, args.len(), 0, most)?;
        let mut checked = Vec::new();
        for arg in args {
            checked.push(self.expect(arg, &Type::String)?);
        }
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::DateGet {
                date: Box::new(object),
                name: name.to_string(),
                args: checked,
            },
        })
    }
}
