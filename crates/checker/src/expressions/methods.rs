//! Methods of arrays and strings.

use crate::dom::part_of;
use crate::expressions::is_string_method;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

impl Checker {
    /// Strings and arrays have methods built in, and classes have their own.
    pub(crate) fn method_call(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        self.method_on(pos, object, method, args, false)
    }

    /// The call on the left of `??`, for the methods that may give nothing:
    /// `find` and `at` exist only there.
    pub(crate) fn method_before_fallback(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        self.method_on(pos, object, method, args, true)
    }

    fn method_on(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
        before_fallback: bool,
    ) -> Option<typed::Expr> {
        // `element.classList` and `element.style` exist only to be used at once.
        if let Some((owner, part)) = part_of(object) {
            let owner = self.value(owner, None)?;
            if matches!(owner.ty, Type::Element | Type::Input) {
                return self.part_method(pos, owner, part, method, args);
            }
        }
        let object_ast = object;
        let object = self.value(object, None)?;
        if matches!(object.ty, Type::Nullable(..)) {
            return self.may_be_null(object_ast, &object.ty);
        }
        let found = type_name(&object.ty);
        let message = format!("method `{method}` is not supported on `{found}`");
        if let Type::Tagged(members) = &object.ty {
            // A property every member has may hold a function.
            let members = members.clone();
            let callee = self.shared_field(pos, object_ast, object, &members, method)?;
            return self.apply_value(pos, method, callee, args);
        }
        if matches!(object.ty, Type::Union(_)) {
            // Only strings, of all the members of a union, have methods.
            let needed = is_string_method(method).then_some(&Type::String);
            return self.needs_narrowing(pos, object_ast, message, needed);
        }
        match (object.ty.clone(), method) {
            (Type::Element | Type::Input, _) => self.element_method(pos, object, method, args),
            (Type::Map(..) | Type::Set(_), name) => {
                self.collection_method(pos, object, name, args, before_fallback)
            }
            (Type::KeyboardEvent | Type::SubmitEvent, "preventDefault") => {
                self.prevent_default(pos, object, args)
            }
            (Type::Object(name), _) => self.own_method_call(pos, object, &name, method, args),
            (Type::Number | Type::I32 | Type::Boolean, name) => {
                self.plain_method(pos, object, name, args)
            }
            (Type::String, "slice") => self.slice(pos, object, args),
            (Type::String, "at") => self.string_at(pos, object, args, before_fallback),
            (Type::String, name) => self.string_method(pos, object, name, args),
            (Type::Array(element), name) => {
                self.array_member(pos, object, *element, name, args, before_fallback)
            }
            _ => self.fail(pos, message),
        }
    }

    /// Reports a method called with fewer than `required` arguments or more
    /// than `most`.
    pub(crate) fn argument_range(
        &mut self,
        pos: Pos,
        name: &str,
        found: usize,
        required: usize,
        most: usize,
    ) -> Option<()> {
        if (required..=most).contains(&found) {
            return Some(());
        }
        let expected = if most == usize::MAX {
            let plural = if required == 1 { "" } else { "s" };
            format!("at least {required} argument{plural}")
        } else if required == most {
            let plural = if required == 1 { "" } else { "s" };
            format!("{required} argument{plural}")
        } else {
            format!("{required} to {most} arguments")
        };
        self.fail(pos, format!("`{name}` expects {expected}, found {found}"))
    }

    pub(crate) fn slice(
        &mut self,
        pos: Pos,
        object: typed::Expr,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        if args.len() > 2 {
            let found = args.len();
            return self.fail(
                pos,
                format!("`slice` expects at most 2 arguments, found {found}"),
            );
        }
        let bounds: Vec<Option<typed::Expr>> =
            args.iter().map(|arg| self.any_number(arg)).collect();
        let bounds = bounds.into_iter().collect::<Option<Vec<_>>>()?;
        let mut bounds = bounds.into_iter().map(Box::new);
        Some(typed::Expr {
            ty: Type::String,
            kind: typed::ExprKind::Slice {
                object: Box::new(object),
                start: bounds.next(),
                end: bounds.next(),
            },
        })
    }
}
