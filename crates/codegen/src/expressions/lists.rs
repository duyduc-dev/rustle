//! Calls of the array methods that take no callback, which the runtime's `Array`
//! provides.

use crate::generator::Generator;
use tsrs_checker::typed::{Expr, ListMethod};

impl Generator {
    pub(crate) fn list_call_text(
        &mut self,
        object: &Expr,
        method: ListMethod,
        args: &[Expr],
    ) -> String {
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
                self.uses_str = true;
                "join(&Str::new(\",\"))".to_string()
            }
            (ListMethod::Slice, []) => "copy()".to_string(),
            (ListMethod::Slice, [start]) => format!("slice_from({})", self.whole(start)),
            (ListMethod::Slice, _) => format!("slice({})", self.list(args)),
            (ListMethod::Concat, _) => {
                let others: Vec<String> = args.iter().map(|other| self.lent(other)).collect();
                format!("concat(&[{}])", others.join(", "))
            }
            (ListMethod::Reverse, _) => "reverse()".to_string(),
            (ListMethod::Splice, [start]) => format!("splice_from({})", self.whole(start)),
            (ListMethod::Splice, [start, count, items @ ..]) => {
                self.uses_array = true;
                let start = self.whole(start);
                let count = self.whole(count);
                let items: Vec<String> = items.iter().map(|item| self.array_item(item)).collect();
                format!("splice({start}, {count}, vec![{}])", items.join(", "))
            }
            (ListMethod::IndexOf | ListMethod::Includes | ListMethod::Splice, _) => {
                unreachable!("the checker counts the arguments")
            }
        };
        format!("{object}.{call}")
    }
}
