//! `Record<string, V>` and `Record<number, V>`: read, write, `in`, `delete`, literal,
//! `Object.keys` and `Object.values`. A record is a runtime `Map` from strings; a
//! number key is turned into its JS text, as JS does. JS puts the keys that are array
//! indexes first, which `Object.keys` takes care of.

use crate::state::Checker;
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::{self, Access, AssignOp, Nothing, Pos, Property, RecordKey, Type};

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

impl Checker {
    /// The key of `record[key]`, `key in record` and `delete record[key]`. As in
    /// TypeScript and JavaScript, any record takes a string or a number, which JS turns
    /// into text (`1.5` is `"1.5"`, `-0` is `"0"`); a `Record<number, V>` takes no text.
    pub(crate) fn record_key(&mut self, key: &ast::Expr, kind: RecordKey) -> Option<typed::Expr> {
        let checked = self.value(key, Some(&Type::Number))?;
        match (&checked.ty, kind) {
            (Type::String, RecordKey::String) => Some(checked),
            (Type::Number | Type::I32, _) => Some(crate::expressions::as_text(checked)),
            (found, kind) => {
                let message = format!(
                    "expected `{}`, found `{}`",
                    kind.word(),
                    crate::type_name::type_name(found)
                );
                self.fail(key.pos, message)
            }
        }
    }

    /// `record[key]`: `undefined` where the key is missing, so the value is a
    /// `V | undefined`, as it would be with `noUncheckedIndexedAccess`.
    pub(crate) fn record_get(
        &mut self,
        object: typed::Expr,
        key: typed::Expr,
        value: &Type,
    ) -> typed::Expr {
        let ty = match value {
            Type::Nullable(..) => value.clone(),
            other => Type::Nullable(Box::new(other.clone()), Nothing::Undefined),
        };
        call(ty, object, Method::Get, vec![key])
    }

    /// `record[key] = value`
    pub(crate) fn record_assignment(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        key: &ast::Expr,
        op: AssignOp,
        value: &ast::Expr,
        (held, kind): (&Type, RecordKey),
    ) -> Option<typed::StmtKind> {
        let key = self.record_key(key, kind);
        if op != AssignOp::Set {
            let help = "write `record[key] = (record[key] ?? 0) + 1`";
            return self.fail_with_help(
                pos,
                "a missing key makes `record[key]` an `undefined`, so it cannot be changed in place",
                help,
            );
        }
        let value = self.expect(value, held);
        let whole = object.ty.clone();
        Some(typed::StmtKind::Call(call(
            whole,
            object,
            Method::Set,
            vec![key?, value?],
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
        let object = self.value(object, None)?;
        let Type::Record(_, kind) = object.ty else {
            let found = crate::type_name::type_name(&object.ty);
            let message = format!("the `in` operator takes a `Record`, found `{found}`");
            return self.fail(pos, message);
        };
        let key = self.record_key(key, kind)?;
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
        let Type::Record(_, kind) = object.ty else {
            let found = crate::type_name::type_name(&object.ty);
            let message = format!("`delete` takes a key of a `Record`, found `{found}`");
            return self.fail(pos, message);
        };
        let key = self.record_key(key, kind)?;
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
        properties: &[Property],
        held: &Type,
        kind: RecordKey,
    ) -> Option<typed::Expr> {
        let ty = Type::Record(Box::new(held.clone()), kind);
        let mut record = typed::Expr {
            ty: ty.clone(),
            kind: typed::ExprKind::NewCollection(Vec::new()),
        };
        let mut failed = false;
        for property in properties {
            if property.name == "..." {
                return self.fail(property.pos, "`...` is not supported in a `Record` literal");
            }
            if kind == RecordKey::Number && property.name.parse::<f64>().is_err() {
                let message = "a `Record<number, V>` literal takes number keys";
                return self.fail(property.pos, message);
            }
            match self.expect(&property.value, held) {
                Some(value) => {
                    let key = typed::Expr {
                        ty: Type::String,
                        kind: typed::ExprKind::String(property.name.encode_utf16().collect()),
                    };
                    // `set` gives the record back, so the calls chain.
                    record = call(ty.clone(), record, Method::Set, vec![key, value]);
                }
                None => failed = true,
            }
        }
        (!failed).then_some(record)
    }

    /// `Object.keys(record)` and `Object.values(record)`.
    pub(crate) fn object_view(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        values: bool,
    ) -> Option<typed::Expr> {
        let object = self.value(object, None)?;
        let Type::Record(held, _) = &object.ty else {
            let found = crate::type_name::type_name(&object.ty);
            let name = if values { "values" } else { "keys" };
            let message = format!("`Object.{name}` takes a `Record`, found `{found}`");
            return self.fail(pos, message);
        };
        let (method, item) = if values {
            (Method::ObjectValues, held.clone())
        } else {
            (Method::ObjectKeys, Box::new(Type::String))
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
    /// print as Node does: a `Record` would be shown as a `Map`, and a `WeakRef`
    /// has no target to show.
    pub(crate) fn unprintable(&self, ty: &Type, seen: &mut Vec<String>) -> Option<&'static str> {
        match ty {
            Type::Record(..) => Some("Record"),
            Type::WeakRef(_) => Some("WeakRef"),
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
