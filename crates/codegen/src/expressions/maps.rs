//! Maps and sets, which the runtime's `Map` and `Set` provide.

use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{CollectionMethod, Expr, Type};

impl Generator {
    pub(crate) fn new_collection_text(&mut self, ty: &Type, args: &[Expr]) -> String {
        // `Map::<K, V>::new()` says what it holds, wherever it is written.
        let text = self.type_text(ty);
        let (name, holds) = text.split_once('<').expect("a type with arguments");
        let path = format!("{name}::<{holds}");
        match args {
            // A map or a record made from a list of pairs.
            [pairs] if matches!(ty, Type::Map(..) | Type::Record(..)) => {
                format!("{path}::from_pairs({})", self.lent(pairs))
            }
            // A map: the keys and values in turn.
            [_, ..] if matches!(ty, Type::Map(..)) => {
                let mut text = format!("{path}::new()");
                for pair in args.chunks(2) {
                    let key = self.array_item(&pair[0]);
                    let value = self.array_item(&pair[1]);
                    text.push_str(&format!(".set({key}, {value})"));
                }
                text
            }
            [items] => format!("{path}::from_array({})", self.lent(items)),
            _ => format!("{path}::new()"),
        }
    }

    pub(crate) fn collection_text(
        &mut self,
        object: &Expr,
        method: CollectionMethod,
        args: &[Expr],
    ) -> String {
        use CollectionMethod as Method;
        // The values of a map may be `null` themselves: then `None` stands for
        // both that and a key that is not there.
        let flatten = matches!(&object.ty, Type::Map(_, value) | Type::Record(value, _)
            if matches!(**value, Type::Nullable(..)));
        let object = self.borrowed(object);
        let call = match (method, args) {
            (Method::Size, _) => "size()".to_string(),
            (Method::Get, [key]) if flatten => format!("get({}).flatten()", self.lent(key)),
            (Method::Get, [key]) => format!("get({})", self.lent(key)),
            (Method::Has, [key]) => format!("has({})", self.lent(key)),
            (Method::Delete, [key]) => format!("delete({})", self.lent(key)),
            (Method::Set, [key, value]) => {
                let key = self.array_item(key);
                format!("set({key}, {})", self.array_item(value))
            }
            (Method::Add, [item]) => format!("add({})", self.array_item(item)),
            (Method::Clear, _) => "clear()".to_string(),
            (Method::Union, [other]) => format!("union({})", self.lent(other)),
            (Method::Intersection, [other]) => format!("intersection({})", self.lent(other)),
            (Method::Difference, [other]) => format!("difference({})", self.lent(other)),
            (Method::SymmetricDifference, [other]) => {
                format!("symmetric_difference({})", self.lent(other))
            }
            (Method::IsSubsetOf, [other]) => format!("is_subset_of({})", self.lent(other)),
            (Method::IsSupersetOf, [other]) => format!("is_superset_of({})", self.lent(other)),
            (Method::IsDisjointFrom, [other]) => format!("is_disjoint_from({})", self.lent(other)),
            (Method::Keys, _) => "keys()".to_string(),
            (Method::Values, _) => "values()".to_string(),
            (Method::Entries, _) => {
                self.need(Need::Tuple);
                self.need(Need::Array);
                "entries_list()".to_string()
            }
            (Method::IndexKeys, _) => "index_keys()".to_string(),
            (Method::ObjectKeys | Method::InKeys, _) => "object_keys()".to_string(),
            (Method::ObjectValues, _) => "object_values()".to_string(),
            (Method::ObjectEntries, _) => {
                self.need(Need::Tuple);
                self.need(Need::Array);
                "object_entries_list()".to_string()
            }
            _ => unreachable!("the checker counts the arguments"),
        };
        format!("{object}.{call}")
    }
}
