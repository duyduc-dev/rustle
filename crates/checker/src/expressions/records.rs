//! `Record<string, V>` and `Record<number, V>`: read, write, `in`, `delete`, literal,
//! `Object.keys` and `Object.values`. A record is a runtime `Map` from strings; a
//! number key is turned into its JS text, as JS does. JS puts the keys that are array
//! indexes first, which `Object.keys` takes care of.

use crate::state::{Checker, Place};
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::{self, AssignOp, Nothing, Pos, RecordKey, Type};

pub(super) fn call(
    ty: Type,
    object: typed::Expr,
    method: Method,
    args: Vec<typed::Expr>,
) -> typed::Expr {
    typed::Expr {
        ty,
        kind: typed::ExprKind::CollectionCall {
            object: Box::new(object),
            method,
            args,
        },
    }
}

/// A key written as `.name`, which is the same as `["name"]`.
pub(super) fn named(name: &str) -> typed::Expr {
    typed::Expr {
        ty: Type::String,
        kind: typed::ExprKind::String(name.encode_utf16().collect()),
    }
}

impl Checker {
    /// The keys a record has, if there is a list: the texts of a union, or the values
    /// of an enum's members.
    pub(crate) fn fixed_keys(&self, kind: &RecordKey) -> Option<Vec<String>> {
        match kind {
            RecordKey::Fixed(keys) => Some(keys.clone()),
            RecordKey::Enum(name) => Some(
                self.enums
                    .get(name)?
                    .members
                    .iter()
                    .map(|member| match &member.value {
                        ast::EnumValue::Number(number) => number.to_string(),
                        ast::EnumValue::Text(text) => text.clone(),
                    })
                    .collect(),
            ),
            _ => None,
        }
    }

    /// The key of `record[key]` and `delete record[key]`. As in TypeScript and
    /// JavaScript, any record takes a string or a number, which JS turns into text
    /// (`1.5` is `"1.5"`, `-0` is `"0"`); a `Record<number, V>` takes no text, and
    /// a record of fixed keys takes only those.
    pub(crate) fn record_key(&mut self, key: &ast::Expr, kind: &RecordKey) -> Option<typed::Expr> {
        let hint = match kind {
            RecordKey::Fixed(keys) => Type::Text(keys.clone()),
            RecordKey::Enum(name) => Type::Enum(name.clone()),
            _ => Type::Number,
        };
        let checked = self.value(key, Some(&hint))?;
        // A member of an enum is its number or text, as a key too, but a record
        // whose keys are an enum takes only that enum.
        let checked = match (&checked.ty, kind) {
            (Type::Enum(of), RecordKey::Enum(wanted)) if of == wanted => {
                self.enum_as_value(checked)
            }
            (Type::Enum(_), RecordKey::Enum(_)) => checked,
            (Type::Enum(_), _) => self.enum_as_value(checked),
            _ => checked,
        };
        let fits = match (&checked.ty, kind) {
            (Type::String, RecordKey::String) => true,
            (Type::Text(texts), RecordKey::Fixed(keys)) => texts.iter().all(|t| keys.contains(t)),
            (Type::Number | Type::I32, RecordKey::String | RecordKey::Number) => {
                return Some(crate::expressions::as_text(checked));
            }
            // The enum's own numbers or texts: its members, and nothing else.
            (Type::I32, RecordKey::Enum(_)) => {
                return Some(crate::expressions::as_text(checked));
            }
            (Type::String, RecordKey::Enum(_)) => true,
            _ => false,
        };
        if fits {
            return Some(checked);
        }
        let message = format!(
            "expected `{}`, found `{}`",
            kind.describe(),
            crate::type_name::type_name(&checked.ty)
        );
        self.fail(key.pos, message)
    }

    /// The key of `key in record`: JavaScript takes any text or number there.
    fn record_key_to_find(&mut self, key: &ast::Expr) -> Option<typed::Expr> {
        let checked = self.value(key, Some(&Type::Number))?;
        match checked.ty {
            Type::String | Type::Text(_) => Some(checked),
            Type::Number | Type::I32 => Some(crate::expressions::as_text(checked)),
            _ => {
                let found = crate::type_name::type_name(&checked.ty);
                self.fail(key.pos, format!("expected `string`, found `{found}`"))
            }
        }
    }

    /// `record.name`, or `record[key]` with a fixed key: a name that is one of the
    /// keys, or any name for a record of any text.
    pub(crate) fn record_name(
        &mut self,
        pos: Pos,
        record: &Type,
        property: &str,
    ) -> Option<typed::Expr> {
        let Type::Record(_, kind) = record else {
            unreachable!("only a record comes here");
        };
        match (kind, self.fixed_keys(kind)) {
            (RecordKey::String, _) => Some(named(property)),
            (_, Some(keys)) if keys.iter().any(|key| key == property) => Some(named(property)),
            (_, Some(_)) => {
                let found = crate::type_name::type_name(record);
                self.fail(pos, format!("`{property}` is not a key of `{found}`"))
            }
            _ => {
                let found = crate::type_name::type_name(record);
                self.fail(pos, format!("`{found}` has no property `{property}`"))
            }
        }
    }

    /// `record[key]`: where the keys are not fixed, `undefined` if the key is
    /// missing, so the value is a `V | undefined`, as it would be with
    /// `noUncheckedIndexedAccess`. A record of fixed keys has every key.
    pub(crate) fn record_get(
        &mut self,
        object: typed::Expr,
        key: typed::Expr,
        value: &Type,
        kind: &RecordKey,
    ) -> typed::Expr {
        let found = |ty| call(ty, object, Method::Get, vec![key]);
        match (value, kind) {
            (Type::Nullable(..), _) => found(value.clone()),
            (other, RecordKey::Fixed(_) | RecordKey::Enum(_)) => {
                let read = found(Type::Nullable(Box::new(other.clone()), Nothing::Undefined));
                typed::Expr {
                    ty: other.clone(),
                    kind: typed::ExprKind::Unwrap(Box::new(read)),
                }
            }
            (other, _) => found(Type::Nullable(Box::new(other.clone()), Nothing::Undefined)),
        }
    }

    /// `record[key]` where the key is known to be there, as inside
    /// `for (const key in record)`: the value, and the program stops if it is not
    /// (JS would give `undefined`, which the types say cannot happen).
    pub(crate) fn record_get_present(
        &mut self,
        object: typed::Expr,
        key: typed::Expr,
        value: &Type,
    ) -> typed::Expr {
        let read = |ty| call(ty, object, Method::Get, vec![key]);
        match value {
            Type::Nullable(..) => read(value.clone()),
            other => {
                let read = read(Type::Nullable(Box::new(other.clone()), Nothing::Undefined));
                typed::Expr {
                    ty: other.clone(),
                    kind: typed::ExprKind::Unwrap(Box::new(read)),
                }
            }
        }
    }

    /// `record[key] = value`, and `record.name = value`. `key_source` is the key as
    /// written, if it was.
    pub(crate) fn record_assignment(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        target: (&ast::Expr, Option<&ast::Expr>, Option<typed::Expr>),
        op: AssignOp,
        value: &ast::Expr,
        (held, kind): (&Type, &RecordKey),
    ) -> Option<typed::StmtKind> {
        let (object_ast, key_source, key) = target;
        let whole = object.ty.clone();
        let new = if op == AssignOp::Set {
            self.expect(value, held)
        } else {
            // `record[key] += v` reads and writes the same place, which is worked
            // out twice here: so neither part may call anything.
            let calls = crate::narrow::may_run_code(object_ast)
                || key_source.is_some_and(crate::narrow::may_run_code);
            if calls {
                let help = "work out the record and the key first: `const place = ...;`";
                return self.fail_with_help(pos, "`+=` has a call in its target", help);
            }
            let current = self.record_get(object.clone(), key.clone()?, held, kind);
            // Where the key may be missing, JS would compute with `undefined`
            // (`NaN`, or the text "undefined"): the program stops instead.
            let current = match current.ty {
                Type::Nullable(..) if !matches!(held, Type::Nullable(..)) => typed::Expr {
                    ty: held.clone(),
                    kind: typed::ExprKind::Unwrap(Box::new(current)),
                },
                _ => current,
            };
            let added = self.assigned_value(pos, held, &Place::Element, op, value);
            added.map(|added| crate::expressions::updated(current, held, op, added))
        };
        Some(typed::StmtKind::Call(call(
            whole,
            object,
            Method::Set,
            vec![key?, new?],
        )))
    }

    /// `key in record`: is the key there?
    pub(crate) fn record_in(
        &mut self,
        pos: Pos,
        key: &ast::Expr,
        object: &ast::Expr,
    ) -> Option<typed::Expr> {
        // JavaScript evaluates the key first, which a call on each side would
        // show.
        if crate::narrow::may_run_code(key) && crate::narrow::may_run_code(object) {
            let help = "work out the key first: `const found: string = ...;`";
            return self.fail_with_help(pos, "`in` has a call on both sides", help);
        }
        if let Some(found) = self.union_in(pos, key, object) {
            return found;
        }
        let key = self.record_key_to_find(key);
        let object = self.value(object, None)?;
        if !matches!(object.ty, Type::Record(..)) {
            let found = crate::type_name::type_name(&object.ty);
            let message = format!("the `in` operator takes a `Record`, found `{found}`");
            return self.fail(pos, message);
        }
        Some(call(Type::Boolean, object, Method::Has, vec![key?]))
    }

    /// `record.hasOwnProperty(key)`, which for a `Record` is `key in record`.
    pub(crate) fn record_has_own(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        self.argument_range(pos, "hasOwnProperty", args.len(), 1, 1)?;
        let key = self.record_key_to_find(&args[0])?;
        Some(call(Type::Boolean, object, Method::Has, vec![key]))
    }

    /// `delete record[key];`
    pub(crate) fn record_delete(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        key: &ast::Expr,
    ) -> Option<typed::StmtKind> {
        let object = self.value(object, None)?;
        let Type::Record(_, kind) = &object.ty else {
            let found = crate::type_name::type_name(&object.ty);
            let message = format!("`delete` takes a key of a `Record`, found `{found}`");
            return self.fail(pos, message);
        };
        if matches!(kind, RecordKey::Fixed(_) | RecordKey::Enum(_)) {
            let found = crate::type_name::type_name(&object.ty);
            let message = format!("a key of `{found}` cannot be deleted: its keys are fixed");
            return self.fail(pos, message);
        }
        let kind = kind.clone();
        let key = self.record_key(key, &kind)?;
        Some(typed::StmtKind::Call(call(
            Type::Boolean,
            object,
            Method::Delete,
            vec![key],
        )))
    }
}
