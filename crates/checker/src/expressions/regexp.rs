//! `RegExp`: `test`, and the methods of strings that take one.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, StringMethod};
use tsrs_frontend::ast::{self, Access, ExprKind, Nothing, Pos, Type};

const HELP: &str = "a `RegExp` offers `test` and `exec` so far";

impl Checker {
    /// `/a/g` and `new RegExp(pattern, flags)`: both texts.
    pub(crate) fn new_regexp(
        &mut self,
        pattern: &ast::Expr,
        flags: Option<&ast::Expr>,
    ) -> Option<typed::Expr> {
        let pattern = self.expect(pattern, &Type::String);
        let flags = flags.map(|flags| self.expect(flags, &Type::String));
        let flags = match flags {
            Some(flags) => Some(Box::new(flags?)),
            None => None,
        };
        Some(typed::Expr {
            ty: Type::RegExp,
            kind: typed::ExprKind::NewRegExp {
                pattern: Box::new(pattern?),
                flags,
            },
        })
    }

    /// `regexp.source`, `regexp.flags`, the flag properties and `lastIndex` (read only).
    pub(crate) fn regexp_property(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        name: &str,
    ) -> Option<typed::Expr> {
        let ty = match name {
            "source" | "flags" => Type::String,
            "global" | "ignoreCase" | "multiline" | "sticky" | "unicode" | "unicodeSets"
            | "dotAll" | "hasIndices" => Type::Boolean,
            "lastIndex" => Type::Number,
            _ => {
                let message = format!("property `{name}` does not exist on `RegExp`");
                let help = "a `RegExp` has `source`, `flags`, `lastIndex` and the flags `global`, \
                            `ignoreCase`, `multiline`, `sticky`, `unicode`, `dotAll` and `hasIndices`";
                return self.fail_with_help(pos, message, help);
            }
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::RegExpProperty {
                regexp: Box::new(object),
                name: name.to_string(),
            },
        })
    }

    pub(crate) fn regexp_method(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if name == "exec" {
            self.argument_range(pos, name, args.len(), 1, 1)?;
            let text = self.expect(&args[0], &Type::String)?;
            let matched = Type::Array(Box::new(Type::String), Access::Full);
            return Some(typed::Expr {
                ty: Type::Nullable(Box::new(matched), Nothing::Null),
                kind: typed::ExprKind::StringCall {
                    object: Box::new(text),
                    method: StringMethod::Exec,
                    args: vec![object],
                },
            });
        }
        if name != "test" {
            let message = format!("method `{name}` is not supported on `RegExp`");
            return self.fail_with_help(pos, message, HELP);
        }
        self.argument_range(pos, name, args.len(), 1, 1)?;
        let text = self.expect(&args[0], &Type::String)?;
        Some(typed::Expr {
            ty: Type::Boolean,
            kind: typed::ExprKind::RegExpTest {
                regexp: Box::new(object),
                text: Box::new(text),
            },
        })
    }

    /// `text.replace(/a/g, "b")` and the others that take a regular expression.
    /// `None` if the first argument is not one, and the ordinary rules apply.
    pub(crate) fn string_regexp_call(
        &mut self,
        pos: Pos,
        object: &typed::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<Option<typed::Expr>> {
        let (method, count, ty) = match name {
            "replace" => (StringMethod::ReplaceRegExp, 2, Type::String),
            "replaceAll" => (StringMethod::ReplaceAllRegExp, 2, Type::String),
            "split" => (
                StringMethod::SplitRegExp,
                1,
                Type::Array(Box::new(Type::String), Access::Full),
            ),
            "match" => (
                StringMethod::Match,
                1,
                Type::Nullable(
                    Box::new(Type::Array(Box::new(Type::String), Access::Full)),
                    Nothing::Null,
                ),
            ),
            "matchAll" => (
                StringMethod::MatchAll,
                1,
                Type::Array(
                    Box::new(Type::Array(Box::new(Type::String), Access::Full)),
                    Access::Full,
                ),
            ),
            "search" => (StringMethod::Search, 1, Type::I32),
            _ => return None,
        };
        let first = args.first()?;
        let probe = matches!(
            first.kind,
            ExprKind::NewRegExp { .. }
                | ExprKind::Variable { .. }
                | ExprKind::Member { .. }
                | ExprKind::Global(_)
        );
        // `match` and `search` have nothing but a regular expression to take.
        if !probe && !matches!(name, "match" | "matchAll" | "search") {
            return None;
        }
        let Some(regexp) = self.value(first, None) else {
            return Some(None);
        };
        if regexp.ty != Type::RegExp {
            if matches!(name, "match" | "matchAll" | "search") {
                let found = type_name(&regexp.ty);
                return Some(self.fail(first.pos, format!("expected `RegExp`, found `{found}`")));
            }
            return None;
        }
        if matches!(name, "replaceAll" | "matchAll") && lacks_global_flag(first) {
            let message = format!("`{name}` needs a regular expression with the `g` flag");
            return Some(self.fail(first.pos, message));
        }
        let _ = object;
        if self
            .argument_range(pos, name, args.len(), count, count)
            .is_none()
        {
            return Some(None);
        }
        let mut checked = vec![regexp];
        let mut method = method;
        if count == 2 {
            // A function is given the match and gives what takes its place.
            let wanted = if matches!(args[1].kind, ExprKind::Arrow(_)) {
                method = match method {
                    StringMethod::ReplaceRegExp => StringMethod::ReplaceRegExpWith,
                    _ => StringMethod::ReplaceAllRegExpWith,
                };
                Type::Function {
                    params: vec![Type::String],
                    returns: Box::new(Type::String),
                }
            } else {
                Type::String
            };
            let Some(with) = self.expect(&args[1], &wanted) else {
                return Some(None);
            };
            checked.push(with);
        }
        Some(Some(typed::Expr {
            ty,
            kind: typed::ExprKind::StringCall {
                object: Box::new(object.clone()),
                method,
                args: checked,
            },
        }))
    }
}

/// Is this a literal whose flags are known, and `g` is not among them?
fn lacks_global_flag(expr: &ast::Expr) -> bool {
    let ExprKind::NewRegExp { flags, .. } = &expr.kind else {
        return false;
    };
    match flags.as_deref().map(|flags| &flags.kind) {
        None => true,
        Some(ExprKind::String(units)) => !units.contains(&u16::from(b'g')),
        Some(_) => false,
    }
}
