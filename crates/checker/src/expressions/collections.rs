//! `new Map()`, `new Set()` and their methods.

use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, CollectionMethod as Method};
use tsrs_frontend::ast::Nothing;
use tsrs_frontend::ast::{self, Pos, Type};

const MAP_METHODS: &str = "a `Map` supports `get`, `set`, `has`, `delete`, `clear`, \
     `forEach`, `keys`, `values` and `size`";
const SET_METHODS: &str = "a `Set` supports `add`, `has`, `delete`, `clear`, `forEach` and `size`";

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
            (Type::Set(item), Some(arg)) => Some(self.expect(arg, &Type::Array(item.clone()))?),
            _ => None,
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::NewCollection(items.into_iter().collect()),
        })
    }

    /// `new Set(items)`, where only the items say what it holds.
    fn set_of(&mut self, items: &ast::Expr) -> Option<typed::Expr> {
        let items_pos = items.pos;
        let items = self.value(items, None)?;
        let item = match &items.ty {
            Type::Array(item)
                if matches!(
                    **item,
                    Type::Number
                        | Type::I32
                        | Type::Boolean
                        | Type::String
                        | Type::Text(_)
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
        before_fallback: bool,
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
            ("set", Some(value)) => (Method::Set, vec![key, value.clone()], whole),
            ("get", Some(value)) if before_fallback => {
                // `null` stands for "not there", also where the values may be it.
                let ty = match value {
                    Type::Nullable(..) => value.clone(),
                    other => Type::Nullable(Box::new(other.clone()), Nothing::Null),
                };
                (Method::Get, vec![key], ty)
            }
            ("get", Some(_)) => {
                let message = "`get` can return `undefined`: give it a fallback with `??`";
                let help = "give a fallback: `map.get(key) ?? null`, or another value";
                return self.fail_with_help(pos, message, help);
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
        call(Type::Array(item), object, method, Vec::new())
    }
}
