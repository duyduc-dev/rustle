//! `new Map()`, `new Set()` and their methods.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::Access;
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, Pos, Type};

const MAP_METHODS: &str = "a `Map` supports `get`, `set`, `has`, `delete`, `clear`, \
     `forEach`, `keys`, `values`, `entries` and `size`";
const SET_METHODS: &str = "a `Set` supports `add`, `has`, `delete`, `clear`, `forEach`, `size`, \
     `union`, `intersection`, `difference`, `symmetricDifference`, `isSubsetOf`, `isSupersetOf` and \
     `isDisjointFrom`; `values()` and `keys()` only in `for ... of`, `...` and `Array.from`";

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
    /// `new Map()` or `new Set(items)`. What it holds is written there or
    /// follows from where it goes.
    pub(crate) fn new_collection(
        &mut self,
        pos: Pos,
        set: bool,
        written: Option<&Type>,
        args: &[ast::Expr],
        expected: Option<&Type>,
    ) -> Option<typed::Expr> {
        let name = if set { "Set" } else { "Map" };
        let fits = |ty: &&Type| matches!((ty, set), (Type::Set(_), true) | (Type::Map(..), false));
        let wanted = written.or(expected.filter(fits)).cloned();
        // As in TS, `new Set(["a"])` holds what the array does.
        if wanted.is_none()
            && set
            && let [items] = args
        {
            return self.set_of(items);
        }
        // A map may start with entries written out.
        if !set && let [entries] = args {
            return self.map_of(pos, wanted, entries);
        }
        let Some(ty) = wanted else {
            let example = if set {
                "new Set<string>()"
            } else {
                "new Map<string, i32>()"
            };
            let message = format!("cannot tell what this `{name}` holds");
            return self.fail_with_help(pos, message, format!("write `{example}`"));
        };
        // A set may start with the items of an array.
        let most = usize::from(set);
        self.argument_range(pos, &format!("new {name}"), args.len(), 0, most)?;
        let items = match (&ty, args.first()) {
            (Type::Set(item), Some(arg)) => {
                let items = Type::Array(item.clone(), Access::ReadOnly);
                Some(self.expect(arg, &items)?)
            }
            _ => None,
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::NewCollection(items.into_iter().collect()),
        })
    }

    /// `new Map([[key, value], ...])`. What it holds is written, follows from where
    /// it goes, or is what the first entry has, as in TS. The typed tree lists the
    /// keys and values in turn.
    fn map_of(
        &mut self,
        pos: Pos,
        wanted: Option<Type>,
        entries: &ast::Expr,
    ) -> Option<typed::Expr> {
        let ast::ExprKind::Array(entries) = &entries.kind else {
            return self.map_from_list(entries);
        };
        let mut pairs = Vec::new();
        for entry in entries {
            match &entry.kind {
                ast::ExprKind::Array(pair) if pair.len() == 2 => pairs.push(pair),
                _ => {
                    let message = "each entry of a `Map` is a `[key, value]` pair";
                    self.fail::<()>(entry.pos, message);
                }
            }
        }
        if pairs.len() != entries.len() {
            return None;
        }
        let (key, value) = match (&wanted, pairs.first()) {
            (Some(Type::Map(key, value)), _) => ((**key).clone(), (**value).clone()),
            (_, Some(first)) => {
                let key = self.value(&first[0], None);
                let value = self.value(&first[1], None);
                let (key, value) = (key?.ty, value?.ty);
                let usable = matches!(
                    key,
                    Type::Number | Type::String | Type::Boolean | Type::Enum(_) | Type::Object(_)
                );
                if !usable {
                    let message = format!("`{}` cannot be the key of a `Map`", type_name(&key));
                    return self.fail(first[0].pos, message);
                }
                (key, value)
            }
            (_, None) => {
                let message = "cannot tell what this `Map` holds";
                return self.fail_with_help(pos, message, "write `new Map<string, i32>()`");
            }
        };
        let mut parts = Vec::new();
        for pair in pairs {
            let key = self.expect(&pair[0], &key);
            let value = self.expect(&pair[1], &value);
            parts.push(key);
            parts.push(value);
        }
        let parts = parts.into_iter().collect::<Option<Vec<_>>>()?;
        Some(typed::Expr {
            ty: Type::Map(Box::new(key), Box::new(value)),
            kind: typed::ExprKind::NewCollection(parts),
        })
    }

    /// `new Set(items)`, where only the items say what it holds.
    fn set_of(&mut self, items: &ast::Expr) -> Option<typed::Expr> {
        let items_pos = items.pos;
        let items = self.value(items, None)?;
        let item = match &items.ty {
            Type::Array(item, _)
                if matches!(
                    **item,
                    Type::Number
                        | Type::I32
                        | Type::Boolean
                        | Type::String
                        | Type::Text(_)
                        | Type::Enum(_)
                        | Type::Object(_)
                ) =>
            {
                item.clone()
            }
            other => {
                let found = type_name(other);
                let message = format!("a `Set` cannot be made from `{found}`");
                let help = "give it an array of strings, numbers, booleans or objects";
                return self.fail_with_help(items_pos, message, help);
            }
        };
        Some(typed::Expr {
            ty: Type::Set(item),
            kind: typed::ExprKind::NewCollection(vec![items]),
        })
    }

    /// A method of the map or set `object`.
    pub(crate) fn collection_method(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        name: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let whole = object.ty.clone();
        let (key, value) = match &whole {
            Type::Map(key, value) => ((**key).clone(), Some((**value).clone())),
            Type::Set(item) => ((**item).clone(), None),
            _ => unreachable!("only maps and sets come here"),
        };
        if name == "forEach" {
            let value = value.unwrap_or_else(|| key.clone());
            return self.each_entry(pos, object, value, key, args);
        }
        // What the method takes, and what it gives.
        let (method, params, result) = match (name, &value) {
            ("has", _) => (Method::Has, vec![key], Type::Boolean),
            ("delete", _) => (Method::Delete, vec![key], Type::Boolean),
            ("clear", _) => (Method::Clear, vec![], Type::Void),
            ("add", None) => (Method::Add, vec![key], whole),
            ("union", None) => (Method::Union, vec![whole.clone()], whole),
            ("intersection", None) => (Method::Intersection, vec![whole.clone()], whole),
            ("difference", None) => (Method::Difference, vec![whole.clone()], whole),
            ("symmetricDifference", None) => {
                (Method::SymmetricDifference, vec![whole.clone()], whole)
            }
            ("isSubsetOf", None) => (Method::IsSubsetOf, vec![whole.clone()], Type::Boolean),
            ("isSupersetOf", None) => (Method::IsSupersetOf, vec![whole.clone()], Type::Boolean),
            ("isDisjointFrom", None) => {
                (Method::IsDisjointFrom, vec![whole.clone()], Type::Boolean)
            }
            ("set", Some(value)) => (Method::Set, vec![key, value.clone()], whole),
            ("get", Some(value)) => {
                // Where the values may be `null`, so may the result: see
                // `is_ambiguous`.
                let ty = match value {
                    Type::Nullable(..) => value.clone(),
                    other => Type::Nullable(Box::new(other.clone()), Nothing::Undefined),
                };
                (Method::Get, vec![key], ty)
            }
            ("entries", Some(value)) => {
                let pair = Type::Tuple(vec![key, value.clone()]);
                (
                    Method::Entries,
                    vec![],
                    Type::Array(Box::new(pair), Access::Full),
                )
            }
            // A set's entries are its items, each twice.
            ("entries", None) => {
                let pair = Type::Tuple(vec![key.clone(), key]);
                (
                    Method::Entries,
                    vec![],
                    Type::Array(Box::new(pair), Access::Full),
                )
            }
            ("keys" | "values", Some(_)) => {
                let message = format!("`{name}` can only be looped over");
                let help = format!("write `for (const item of map.{name}())`");
                return self.fail_with_help(pos, message, help);
            }
            _ => {
                let message = format!(
                    "method `{name}` is not supported on `{}`",
                    type_name(&whole)
                );
                let help = if value.is_some() {
                    MAP_METHODS
                } else {
                    SET_METHODS
                };
                return self.fail_with_help(pos, message, help);
            }
        };
        self.argument_range(pos, name, args.len(), params.len(), params.len())?;
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .zip(&params)
            .map(|(arg, param)| self.expect(arg, param))
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        Some(call(result, object, method, args))
    }

    /// `map.size`
    pub(crate) fn collection_size(&mut self, object: typed::Expr) -> typed::Expr {
        call(Type::I32, object, Method::Size, Vec::new())
    }

    /// What `for (const x of map.keys())` goes through, typed as a list of the
    /// items. Nothing else makes one.
    pub(crate) fn map_view(&mut self, object: typed::Expr, keys: bool) -> typed::Expr {
        let Type::Map(key, value) = &object.ty else {
            unreachable!("only a map has these");
        };
        let (method, item) = if keys {
            (Method::Keys, key.clone())
        } else {
            (Method::Values, value.clone())
        };
        call(Type::Array(item, Access::Full), object, method, Vec::new())
    }
}

impl Checker {
    /// `new Map(pairs)`, where `pairs` is a list of `[key, value]` pairs that is
    /// not written out.
    fn map_from_list(&mut self, pairs: &ast::Expr) -> Option<typed::Expr> {
        let list = self.value(pairs, None)?;
        let types = match &list.ty {
            Type::Array(pair, _) => match &**pair {
                Type::Tuple(members) if members.len() == 2 => {
                    Some((members[0].clone(), members[1].clone()))
                }
                _ => None,
            },
            _ => None,
        };
        let Some((key, value)) = types else {
            let message = "a `Map` starts from a list of `[key, value]` pairs";
            let help = "write `new Map<string, i32>([[\"a\", 1]])`, or give it an array of pairs";
            return self.fail_with_help(pairs.pos, message, help);
        };
        let usable = matches!(
            key,
            Type::Number | Type::String | Type::Boolean | Type::Enum(_) | Type::Object(_)
        );
        if !usable {
            let message = format!("`{}` cannot be the key of a `Map`", type_name(&key));
            return self.fail(pairs.pos, message);
        }
        Some(typed::Expr {
            ty: Type::Map(Box::new(key), Box::new(value)),
            kind: typed::ExprKind::NewCollection(vec![list]),
        })
    }
}
