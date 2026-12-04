//! `JSON.parse`: it makes what the code says it wants, if that is something
//! JSON has.

use crate::state::Checker;
use crate::typed;
use std::collections::HashSet;
use tsrs_frontend::ast::{self, ConsoleMethod, Pos, RecordKey, Type};

impl Checker {
    /// `JSON.parse(text)` where a value of type `wanted` is wanted.
    pub(crate) fn json_parse(
        &mut self,
        pos: Pos,
        args: &[ast::Expr],
        wanted: Option<&Type>,
    ) -> Option<typed::Expr> {
        let Some(target) = wanted else {
            let message = "`JSON.parse` needs to know what it makes: write the type, as in \
                           `const x: T = JSON.parse(text)`";
            return self.fail(pos, message);
        };
        let [text] = args else {
            unreachable!("the frontend checks the count");
        };
        let text = self.expect(text, &Type::String);
        self.json_target(pos, target, false, &mut HashSet::new())?;
        Some(typed::Expr {
            ty: target.clone(),
            kind: typed::ExprKind::Console {
                method: ConsoleMethod::Parse,
                args: vec![text?],
            },
        })
    }

    /// `structuredClone(value)`: as a copy made through text, so it works for
    /// what `JSON.stringify` can write and `JSON.parse` can make.
    pub(crate) fn structured_clone(&mut self, pos: Pos, args: &[ast::Expr]) -> Option<typed::Expr> {
        let [arg] = args else {
            unreachable!("the frontend checks the count");
        };
        let value = self.value(arg, None)?;
        self.check_json(arg.pos, &value.ty)?;
        let ty = value.ty.clone();
        self.json_target(pos, &ty, false, &mut HashSet::new())?;
        let text = typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::Console {
                method: ConsoleMethod::Stringify,
                args: vec![self.console_argument_of(arg, value)?],
            },
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::Console {
                method: ConsoleMethod::Parse,
                args: vec![text],
            },
        })
    }

    /// Can JSON make a value of this type? `field`: it is a property, which may
    /// be left out where it is optional.
    fn json_target(
        &mut self,
        pos: Pos,
        ty: &Type,
        field: bool,
        seen: &mut HashSet<String>,
    ) -> Option<()> {
        let cannot = |this: &mut Self, what: &str| {
            this.fail(pos, format!("`JSON.parse` cannot make {what}"))
        };
        match ty {
            Type::Number | Type::I32 | Type::Boolean | Type::String => Some(()),
            Type::Array(item, _) => self.json_target(pos, item, false, seen),
            Type::Nullable(inner, ast::Nothing::Undefined) if field => {
                self.json_target(pos, inner, false, seen)
            }
            Type::Nullable(_, ast::Nothing::Undefined) => cannot(
                self,
                "a value that may be `undefined`: JSON has no `undefined`",
            ),
            Type::Nullable(inner, _) => self.json_target(pos, inner, false, seen),
            Type::Record(value, RecordKey::String | RecordKey::Number) => {
                self.json_target(pos, value, false, seen)
            }
            Type::Record(..) => cannot(self, "a `Record` with fixed keys yet"),
            Type::Object(name) => self.json_object(pos, name, seen),
            // Only numbers, texts and booleans: objects need a `kind`, and are `Tagged`.
            Type::Union(_) => Some(()),
            Type::Tagged(names) if names.iter().all(|name| self.tag_of(name).is_none()) => cannot(
                self,
                "a union of objects with no `kind`: JSON cannot tell them apart",
            ),
            Type::Tagged(names) => {
                let mut all = Some(());
                for name in names {
                    all = all.and(self.json_object(pos, name, seen));
                }
                all
            }
            Type::Text(_) | Type::Enum(_) => Some(()),
            Type::Tuple(items) => {
                let mut all = Some(());
                for item in items {
                    all = all.and(self.json_target(pos, item, false, seen));
                }
                all
            }
            Type::Map(..) => cannot(self, "a `Map`: JSON has no such thing"),
            Type::Set(_) => cannot(self, "a `Set`: JSON has no such thing"),
            Type::Function { .. } => cannot(self, "a function"),
            _ => cannot(self, "a value of this type"),
        }
    }

    fn json_object(&mut self, pos: Pos, name: &str, seen: &mut HashSet<String>) -> Option<()> {
        let info = &self.types[name];
        if info.kind == ast::TypeKind::Class {
            let message = "a class cannot be made by `JSON.parse`: its methods would be missing";
            return self.fail_with_help(pos, message, "make an interface of its properties");
        }
        if info.is_trait {
            let message = "an interface that a class implements or extends cannot be made by \
                           `JSON.parse` yet";
            return self.fail(pos, message);
        }
        if !seen.insert(name.to_string()) {
            return Some(());
        }
        let fields: Vec<Type> = info.fields.iter().map(|field| field.ty.clone()).collect();
        let mut all = Some(());
        for field in &fields {
            all = all.and(self.json_target(pos, field, true, seen));
        }
        all
    }
}
