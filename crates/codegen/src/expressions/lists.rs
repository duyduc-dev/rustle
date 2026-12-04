//! Calls of the array methods that take no callback, which the runtime's `Array`
//! provides.

use crate::generator::Generator;
use crate::needs::Need;
use tsrs_checker::typed::{Expr, ListMethod, Type};

impl Generator {
    pub(crate) fn list_call_text(
        &mut self,
        object: &Expr,
        method: ListMethod,
        args: &[Expr],
    ) -> String {
        let flatten = method == ListMethod::At && holds_nullable(&object.ty);
        let numbers = matches!(&object.ty, Type::Array(item, _) if matches!(**item, Type::Number | Type::I32));
        let object = self.borrowed(object);
        let call = match (method, args) {
            (ListMethod::IndexOf, [item]) => format!("index_of({})", self.lent(item)),
            (ListMethod::IndexOf, [item, from]) => {
                let item = self.lent(item);
                format!("index_of_from({item}, {})", self.whole(from))
            }
            (ListMethod::Includes, [item]) => format!("includes({})", self.lent(item)),
            (ListMethod::Includes, [item, from]) => {
                let item = self.lent(item);
                format!("includes_from({item}, {})", self.whole(from))
            }
            (ListMethod::Join, [separator]) => format!("join({})", self.lent(separator)),
            (ListMethod::Join, _) => {
                self.need(Need::Str);
                "join(&Str::ascii(\",\"))".to_string()
            }
            (ListMethod::Slice, []) => "copy()".to_string(),
            (ListMethod::Slice, [start]) => format!("slice_from({})", self.whole(start)),
            (ListMethod::Slice, _) => format!("slice({})", self.list(args)),
            (ListMethod::Concat, _) => {
                let others: Vec<String> = args.iter().map(|other| self.lent(other)).collect();
                format!("concat(&[{}])", others.join(", "))
            }
            (ListMethod::Reverse, _) => "reverse()".to_string(),
            (ListMethod::Fill, [value]) => {
                format!("fill({}, 0.0, f64::INFINITY)", self.array_item(value))
            }
            (ListMethod::Fill, [value, start]) => {
                format!(
                    "fill({}, {}, f64::INFINITY)",
                    self.array_item(value),
                    self.whole(start)
                )
            }
            (ListMethod::Fill, [value, start, end]) => {
                let (start, end) = (self.whole(start), self.whole(end));
                format!("fill({}, {start}, {end})", self.array_item(value))
            }
            (ListMethod::SortDefault, _) => {
                self.need(Need::Str);
                if numbers {
                    "sort_by_text(|item| Str::from(*item))".to_string()
                } else {
                    "sort_by_text(|item| item.clone())".to_string()
                }
            }
            (ListMethod::Splice, [start]) => format!("splice_from({})", self.whole(start)),
            (ListMethod::Splice, [start, count, items @ ..]) => {
                self.need(Need::Array);
                let start = self.whole(start);
                let count = self.whole(count);
                let items: Vec<String> = items.iter().map(|item| self.array_item(item)).collect();
                format!("splice({start}, {count}, vec![{}])", items.join(", "))
            }
            (ListMethod::ToSpliced, [start]) => {
                format!("to_spliced_from({})", self.whole(start))
            }
            (ListMethod::ToSpliced, [start, count, items @ ..]) => {
                self.need(Need::Array);
                let start = self.whole(start);
                let count = self.whole(count);
                let items: Vec<String> = items.iter().map(|item| self.array_item(item)).collect();
                format!("to_spliced({start}, {count}, vec![{}])", items.join(", "))
            }
            (ListMethod::With, [index, value]) => {
                format!("with({}, {})", self.whole(index), self.array_item(value))
            }
            (ListMethod::LastIndexOf, [item]) => {
                format!("last_index_of({})", self.lent(item))
            }
            (ListMethod::LastIndexOf, [item, from]) => {
                let item = self.lent(item);
                format!("last_index_of_from({item}, {})", self.whole(from))
            }
            (ListMethod::Flat, _) => {
                self.need(Need::Array);
                "flat()".to_string()
            }
            // The items may be `null` themselves: `None` stands for both.
            (ListMethod::At, [index]) if flatten => {
                format!("at({}).flatten()", self.whole(index))
            }
            (ListMethod::At, [index]) => format!("at({})", self.whole(index)),
            (ListMethod::Lookup, [index]) => format!("lookup({})", self.whole(index)),
            (ListMethod::Keys, _) => "keys_list()".to_string(),
            (ListMethod::Entries, _) => {
                self.need(Need::Tuple);
                "entries_list()".to_string()
            }
            (ListMethod::SetLength, [length]) => format!("set_length({})", self.whole(length)),
            (
                ListMethod::IndexOf
                | ListMethod::Includes
                | ListMethod::Splice
                | ListMethod::Fill
                | ListMethod::ToSpliced
                | ListMethod::With,
                _,
            )
            | (
                ListMethod::LastIndexOf
                | ListMethod::At
                | ListMethod::Lookup
                | ListMethod::SetLength,
                _,
            ) => {
                unreachable!("the checker counts the arguments")
            }
        };
        format!("{object}.{call}")
    }
}

/// Is this an array whose items may be `null`?
fn holds_nullable(array: &Type) -> bool {
    matches!(array, Type::Array(item, _) if matches!(**item, Type::Nullable(..)))
}
