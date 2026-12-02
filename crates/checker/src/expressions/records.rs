//! `Record<string, V>` and `Record<number, V>`: read, write, `in`, `delete`, literal,
//! `Object.keys` and `Object.values`. A record is a runtime `Map` from strings; a
//! number key is turned into its JS text, as JS does. JS puts the keys that are array
//! indexes first, which `Object.keys` takes care of.

use crate::state::{Checker, Place};
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::{
    self, Access, AssignOp, Nothing, ObjectViewKind, Pos, Property, RecordKey, Type,
};

fn call(ty: Type, object: typed::Expr, method: Method, args: Vec<typed::Expr>) -> typed::Expr {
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
fn named(name: &str) -> typed::Expr {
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
        let fixed = matches!(kind, RecordKey::Fixed(_) | RecordKey::Enum(_));
        if op != AssignOp::Set && !fixed {
            let help = "write `record[key] = (record[key] ?? 0) + 1`";
            return self.fail_with_help(
                pos,
                "a missing key makes `record[key]` an `undefined`, so it cannot be changed in place",
                help,
            );
        }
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
        let key = self.record_key_to_find(key);
        let object = self.value(object, None)?;
        if !matches!(object.ty, Type::Record(..)) {
            let found = crate::type_name::type_name(&object.ty);
            let message = format!("the `in` operator takes a `Record`, found `{found}`");
            return self.fail(pos, message);
        }
        Some(call(Type::Boolean, object, Method::Has, vec![key?]))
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

    /// `{ a: 1, b: 2 }` where a `Record` is wanted.
    pub(crate) fn record_literal(
        &mut self,
        pos: Pos,
        properties: &[Property],
        held: &Type,
        kind: &RecordKey,
    ) -> Option<typed::Expr> {
        let ty = Type::Record(Box::new(held.clone()), kind.clone());
        // A record of fixed keys has exactly those, as in TS.
        if let Some(keys) = self.fixed_keys(kind) {
            let written = |key: &str| properties.iter().any(|p| p.name == key);
            let shown = crate::type_name::type_name(&ty);
            if let Some(missing) = keys.iter().find(|key| !written(key)) {
                let message = format!("property `{missing}` is missing, which `{shown}` requires");
                return self.fail(pos, message);
            }
            if let Some(extra) = properties
                .iter()
                .find(|p| p.name != "..." && !keys.contains(&p.name))
            {
                let message = format!("`{}` is not a key of `{shown}`", extra.name);
                return self.fail(extra.pos, message);
            }
        }
        let mut record = typed::Expr {
            ty: ty.clone(),
            kind: typed::ExprKind::NewCollection(Vec::new()),
        };
        let mut failed = false;
        for property in properties {
            if property.name == "..." {
                return self.fail(property.pos, "`...` is not supported in a `Record` literal");
            }
            if *kind == RecordKey::Number && property.name.parse::<f64>().is_err() {
                let message = "a `Record<number, V>` literal takes number keys";
                return self.fail(property.pos, message);
            }
            match self.expect(&property.value, held) {
                Some(value) => {
                    // `set` gives the record back, so the calls chain.
                    record = call(
                        ty.clone(),
                        record,
                        Method::Set,
                        vec![named(&property.name), value],
                    );
                }
                None => failed = true,
            }
        }
        (!failed).then_some(record)
    }

    /// `Object.keys(record)` and `Object.values(record)`. `Object.entries` can only
    /// be looped over: its pairs are tuples, which tsrs does not have.
    pub(crate) fn object_view(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        view: ObjectViewKind,
    ) -> Option<typed::Expr> {
        let object = self.value(object, None)?;
        let Type::Record(held, _) = &object.ty else {
            let found = crate::type_name::type_name(&object.ty);
            let name = match view {
                ObjectViewKind::Keys => "keys",
                ObjectViewKind::Values => "values",
                ObjectViewKind::Entries => "entries",
            };
            let message = format!("`Object.{name}` takes a `Record`, found `{found}`");
            return self.fail(pos, message);
        };
        let (method, item) = match view {
            ObjectViewKind::Values => (Method::ObjectValues, held.clone()),
            ObjectViewKind::Keys => (Method::ObjectKeys, Box::new(Type::String)),
            ObjectViewKind::Entries => {
                let message = "`Object.entries` can only be looped over, as in \
                               `for (const [key, value] of Object.entries(r))`";
                return self.fail(pos, message);
            }
        };
        Some(call(
            Type::Array(item, Access::Full),
            object,
            method,
            Vec::new(),
        ))
    }
}

impl Checker {
    /// What printing a value of this type would reach that the console cannot
    /// show: a `WeakRef` has no target to show.
    pub(crate) fn unprintable(&self, ty: &Type, seen: &mut Vec<String>) -> Option<&'static str> {
        match ty {
            Type::WeakRef(_) => Some("WeakRef"),
            Type::Error => Some("Error"),
            Type::Array(inner, _) | Type::Nullable(inner, _) | Type::Set(inner) => {
                self.unprintable(inner, seen)
            }
            Type::Map(key, value) => self
                .unprintable(key, seen)
                .or_else(|| self.unprintable(value, seen)),
            Type::Union(members) => members.iter().find_map(|m| self.unprintable(m, seen)),
            Type::Object(name) => self.object_unprintable(name, seen),
            Type::Tagged(names) => names
                .iter()
                .find_map(|name| self.object_unprintable(name, seen)),
            _ => None,
        }
    }

    fn object_unprintable(&self, name: &str, seen: &mut Vec<String>) -> Option<&'static str> {
        if seen.iter().any(|done| done == name) {
            return None;
        }
        seen.push(name.to_string());
        let fields = &self.types[name].fields;
        fields
            .iter()
            .find_map(|field| self.unprintable(&field.ty, seen))
    }
}
