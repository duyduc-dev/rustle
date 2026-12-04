//! The array methods that take no callback.

use crate::conversions::changeable;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed::{self, ListMethod};
use tsrs_frontend::ast::{self, Access, Pos, Type};

impl Checker {
    pub(crate) fn list_call(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        element: Type,
        name: &str,
        method: ListMethod,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let (required, most) = match method {
            ListMethod::IndexOf | ListMethod::Includes => (1, 2),
            ListMethod::Join if name == "toString" => (0, 0),
            ListMethod::Join => (0, 1),
            ListMethod::Slice if name == "values" => (0, 0),
            ListMethod::Slice => (0, 2),
            ListMethod::Keys | ListMethod::Entries => (0, 0),
            ListMethod::Concat => (0, usize::MAX),
            ListMethod::Reverse | ListMethod::SortDefault => (0, 0),
            ListMethod::Splice | ListMethod::ToSpliced => (1, usize::MAX),
            ListMethod::With => (2, 2),
            ListMethod::Fill => (1, 3),
            ListMethod::LastIndexOf => (1, 2),
            ListMethod::Flat => (0, 0),
            ListMethod::At | ListMethod::Lookup | ListMethod::SetLength => {
                unreachable!("checked by itself")
            }
        };
        self.argument_range(pos, name, args.len(), required, most)?;
        self.items_allow(pos, name, method, &element)?;
        // Every argument is checked before giving up on any of them.
        let checked: Vec<Option<typed::Expr>> = args
            .iter()
            .enumerate()
            .map(|(position, arg)| match method {
                // The item looked for, then where to start.
                ListMethod::IndexOf | ListMethod::LastIndexOf | ListMethod::Includes
                    if position == 0 =>
                {
                    self.expect(arg, &element)
                }
                ListMethod::Join => self.expect(arg, &Type::String),
                ListMethod::Concat => {
                    // What is added is only read, so a `readonly` array will do.
                    let added = Type::Array(Box::new(element.clone()), Access::ReadOnly);
                    self.expect(arg, &added)
                }
                // Where to start and how many to take out, then what to put in.
                ListMethod::Splice | ListMethod::ToSpliced if position > 1 => {
                    self.expect(arg, &element)
                }
                ListMethod::With if position == 1 => self.expect(arg, &element),
                ListMethod::Fill if position == 0 => self.expect(arg, &element),
                _ => self.any_number(arg),
            })
            .collect();
        let args = checked.into_iter().collect::<Option<Vec<_>>>()?;
        let ty = match method {
            ListMethod::IndexOf | ListMethod::LastIndexOf => Type::I32,
            // `items_allow` has made sure that the items are arrays.
            ListMethod::Flat => changeable(&element),
            ListMethod::At | ListMethod::Lookup | ListMethod::SetLength => {
                unreachable!("checked by itself")
            }
            ListMethod::Includes => Type::Boolean,
            ListMethod::Join => Type::String,
            ListMethod::Keys => Type::Array(Box::new(Type::I32), Access::Full),
            ListMethod::Entries => Type::Array(
                Box::new(Type::Tuple(vec![Type::I32, element.clone()])),
                Access::Full,
            ),
            ListMethod::Slice | ListMethod::Concat | ListMethod::ToSpliced | ListMethod::With => {
                changeable(&object.ty)
            }
            // These give a `readonly` array none of its own: they are rejected.
            ListMethod::Reverse
            | ListMethod::Splice
            | ListMethod::SortDefault
            | ListMethod::Fill => object.ty.clone(),
        };
        Some(typed::Expr {
            ty,
            kind: typed::ExprKind::ListCall {
                object: Box::new(object),
                method,
                args,
            },
        })
    }

    /// Searching compares items, and joining turns them into text. Not every
    /// type can.
    fn items_allow(
        &mut self,
        pos: Pos,
        name: &str,
        method: ListMethod,
        element: &Type,
    ) -> Option<()> {
        let inner = match element {
            Type::Nullable(inner, _) => inner,
            other => other,
        };
        let plain = matches!(
            inner,
            Type::Number | Type::I32 | Type::Boolean | Type::String | Type::Text(_)
        );
        let (allowed, help) = match method {
            ListMethod::IndexOf | ListMethod::LastIndexOf | ListMethod::Includes => {
                let same = matches!(
                    inner,
                    Type::Object(_) | Type::Element | Type::Input | Type::Enum(_)
                );
                (
                    plain || same,
                    "use `findIndex` with a function that compares",
                )
            }
            ListMethod::Join => (plain, "turn the items into text first, with `map`"),
            ListMethod::Flat => (
                matches!(element, Type::Array(..)),
                "it makes one array out of an array of arrays",
            ),
            _ => (true, ""),
        };
        if allowed {
            return Some(());
        }
        let found = type_name(element);
        let message = format!("`{name}` does not work on items of type `{found}`");
        self.fail_with_help(pos, message, help)
    }
}
