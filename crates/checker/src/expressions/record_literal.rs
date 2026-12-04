//! `{ a: 1 }` where a `Record` is wanted, and `Object.keys` and `Object.values`.

use super::records::{call, named};
use crate::state::Checker;
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::{self, Access, ObjectViewKind, Pos, Property, RecordKey, Type};

impl Checker {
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
            if let Some(property) = properties.iter().find(|p| p.computed.is_some()) {
                let message =
                    "a computed key `[key]` needs a `Record` whose keys are any text or number";
                return self.fail(property.pos, message);
            }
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
            if let Some(key) = &property.computed {
                let key = self.record_key(key, kind);
                let value = self.expect(&property.value, held);
                match (key, value) {
                    (Some(key), Some(value)) => {
                        record = call(ty.clone(), record, Method::Set, vec![key, value]);
                    }
                    _ => failed = true,
                }
                continue;
            }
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
        if view == ObjectViewKind::FromEntries {
            return self.entries_to_record(pos, object);
        }
        let object = self.value(object, None)?;
        if view == ObjectViewKind::InKeys && matches!(object.ty, Type::Array(..)) {
            let keys = Type::Array(Box::new(Type::String), Access::Full);
            return Some(call(keys, object, Method::IndexKeys, Vec::new()));
        }
        let Type::Record(held, _) = &object.ty else {
            let found = crate::type_name::type_name(&object.ty);
            let name = match view {
                ObjectViewKind::InKeys => "for ... in".to_string(),
                ObjectViewKind::Keys => "Object.keys".to_string(),
                ObjectViewKind::Values => "Object.values".to_string(),
                ObjectViewKind::Entries => "Object.entries".to_string(),
                ObjectViewKind::FromEntries => unreachable!("handled above"),
            };
            let message = format!("`{name}` takes a `Record`, found `{found}`");
            return self.fail(pos, message);
        };
        let (method, item) = match view {
            ObjectViewKind::Values => (Method::ObjectValues, held.clone()),
            ObjectViewKind::Keys | ObjectViewKind::InKeys => {
                (Method::ObjectKeys, Box::new(Type::String))
            }
            ObjectViewKind::FromEntries => unreachable!("handled above"),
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
    /// `Object.fromEntries(pairs)`: a `Record<string, V>` made from a list of
    /// `[string, V]` pairs. A key that comes twice keeps the last value.
    fn entries_to_record(&mut self, pos: Pos, pairs: &ast::Expr) -> Option<typed::Expr> {
        let pairs = self.value(pairs, None)?;
        let held = match &pairs.ty {
            Type::Array(pair, _) => match &**pair {
                Type::Tuple(members) if members.len() == 2 && members[0] == Type::String => {
                    Some(members[1].clone())
                }
                _ => None,
            },
            _ => None,
        };
        let Some(held) = held else {
            let found = crate::type_name::type_name(&pairs.ty);
            let message = format!(
                "`Object.fromEntries` takes a list of `[string, value]` pairs, found `{found}`"
            );
            let help =
                "write the callback of `map` with its type: `(k): [string, number] => [k, 1]`";
            return self.fail_with_help(pos, message, help);
        };
        Some(typed::Expr {
            ty: Type::Record(Box::new(held), RecordKey::String),
            kind: typed::ExprKind::NewCollection(vec![pairs]),
        })
    }
}
