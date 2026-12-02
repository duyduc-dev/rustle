//! `Record<string, V>`: read, write, literal, `Object.keys` and `Object.values`.
//! A record is a runtime `Map` from strings; JS puts the keys that are array
//! indexes first, which `Object.keys` takes care of.

use crate::state::Checker;
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::{self, Access, AssignOp, Nothing, Pos, Property, Type};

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
        held: &Type,
    ) -> Option<typed::StmtKind> {
        let key = self.expect(key, &Type::String);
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

    /// `{ a: 1, b: 2 }` where a `Record` is wanted.
    pub(crate) fn record_literal(
        &mut self,
        properties: &[Property],
        held: &Type,
    ) -> Option<typed::Expr> {
        let ty = Type::Record(Box::new(held.clone()));
        let mut record = typed::Expr {
            ty: ty.clone(),
            kind: typed::ExprKind::NewCollection(Vec::new()),
        };
        let mut failed = false;
        for property in properties {
            if property.name == "..." {
                return self.fail(property.pos, "`...` is not supported in a `Record` literal");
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
        let Type::Record(held) = &object.ty else {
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
    /// Can printing a value of this type reach a `Record`? The console would
    /// print it as a `Map`, which Node does not.
    pub(crate) fn holds_record(&self, ty: &Type, seen: &mut Vec<String>) -> bool {
        match ty {
            Type::Record(_) => true,
            Type::Array(inner, _) | Type::Nullable(inner, _) | Type::Set(inner) => {
                self.holds_record(inner, seen)
            }
            Type::Map(key, value) => self.holds_record(key, seen) || self.holds_record(value, seen),
            Type::Union(members) => members.iter().any(|m| self.holds_record(m, seen)),
            Type::Object(name) => self.object_holds_record(name, seen),
            Type::Tagged(names) => names
                .iter()
                .any(|name| self.object_holds_record(name, seen)),
            _ => false,
        }
    }

    fn object_holds_record(&self, name: &str, seen: &mut Vec<String>) -> bool {
        if seen.iter().any(|done| done == name) {
            return false;
        }
        seen.push(name.to_string());
        let fields = &self.types[name].fields;
        fields
            .iter()
            .any(|field| self.holds_record(&field.ty, seen))
    }
}
