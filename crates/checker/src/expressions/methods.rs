//! Methods of arrays and strings.

use crate::expressions::is_numeric;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use tsrs_frontend::ast::{self, Pos, Type};

pub(crate) fn array_method(name: &str) -> Option<typed::ArrayMethod> {
    use crate::typed::ArrayMethod as Method;
    Some(match name {
        "map" => Method::Map,
        "filter" => Method::Filter,
        "forEach" => Method::ForEach,
        "reduce" => Method::Reduce,
        "some" => Method::Some,
        "every" => Method::Every,
        "findIndex" => Method::FindIndex,
        _ => return None,
    })
}

impl Checker {
    /// Strings have `slice`, arrays have `push` and `pop`, and classes have
    /// their own methods.
    pub(crate) fn method_call(
        &mut self,
        pos: Pos,
        object: &ast::Expr,
        method: &str,
        args: &[ast::Expr],
    ) -> Option<typed::Expr> {
        let object_ast = object;
        let object = self.value(object, None)?;
        if matches!(object.ty, Type::Nullable(_)) {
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
            // `slice` is the one method a member of a union can have.
            let needed = (method == "slice").then_some(&Type::String);
            return self.needs_narrowing(pos, object_ast, message, needed);
        }
        match (object.ty.clone(), method) {
            (Type::Element | Type::Input, _) => self.element_method(pos, object, method, args),
            (Type::Object(name), _) => self.own_method_call(pos, object, &name, method, args),
            (Type::String, "slice") => self.slice(pos, object, args),
            (Type::Array(element), "push") => {
                let [arg] = args else {
                    self.wrong_argument_count(pos, "push", 1, args.len());
                    return None;
                };
                Some(typed::Expr {
                    ty: Type::I32,
                    kind: typed::ExprKind::Push {
                        value: Box::new(self.expect(arg, &element)?),
                        object: Box::new(object),
                    },
                })
            }
            (Type::Array(element), "pop") => {
                if !args.is_empty() {
                    self.wrong_argument_count(pos, "pop", 0, args.len());
                    return None;
                }
                Some(typed::Expr {
                    ty: *element,
                    kind: typed::ExprKind::Pop(Box::new(object)),
                })
            }
            (Type::String, _) => {
                self.fail_with_help(pos, message, "strings support `slice` so far")
            }
            (Type::Array(element), name) if array_method(name).is_some() => {
                let method = array_method(name).expect("just checked");
                self.array_call(pos, object, *element, name, method, args)
            }
            (Type::Array(_), name) => {
                let help = if name == "find" {
                    "`find` can return `undefined`: use `findIndex`"
                } else {
                    "arrays support `push`, `pop`, `map`, `filter`, `forEach`, `reduce`, \
                     `some`, `every` and `findIndex` so far"
                };
                self.fail_with_help(pos, message, help)
            }
            _ => self.fail(pos, message),
        }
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
        let mut bounds = Vec::new();
        for arg in args {
            let checked = self.value(arg, None);
            bounds.push(match checked {
                Some(checked) if !is_numeric(&checked.ty) => {
                    let found = type_name(&checked.ty);
                    self.fail(arg.pos, format!("expected `number`, found `{found}`"))
                }
                other => other,
            });
        }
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
