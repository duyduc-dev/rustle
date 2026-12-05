//! Calls of generic functions.
//!
//! A generic function is never checked as it is written. A call works out what
//! each type parameter stands for, from the types written in `<...>` or from the
//! arguments, and asks for a copy of the function with those types in it, under a
//! name of its own. That copy is checked like any other function, so everything
//! after this point sees only functions with concrete types.

use crate::closures::Context;
use crate::objects::signature_of;
use crate::state::Checker;
use crate::type_name::type_name;
use crate::typed;
use std::collections::HashMap;
use tsrs_frontend::ast::{self, ExprKind, Pos, Type};

/// What each type parameter stands for, so far.
pub(crate) type Found = HashMap<String, Type>;

impl Checker {
    pub(crate) fn generic_call(&mut self, expr: &ast::Expr) -> Option<typed::Expr> {
        let ExprKind::GenericCall {
            callee,
            type_args,
            args,
        } = &expr.kind
        else {
            unreachable!("the caller checked");
        };
        let generic = self.generics[callee].clone();
        let wanted = &generic.type_params;
        if !type_args.is_empty() && type_args.len() != wanted.len() {
            let plural = if wanted.len() == 1 { "" } else { "s" };
            let message = format!(
                "`{callee}` expects {} type argument{plural}, found {}",
                wanted.len(),
                type_args.len()
            );
            return self.fail(expr.pos, message);
        }
        let fixed =
            generic.params.len() - usize::from(generic.params.last().is_some_and(|p| p.rest));
        let has_rest = fixed != generic.params.len();
        if args.len() < fixed || (!has_rest && args.len() != fixed) {
            if has_rest {
                let message = format!(
                    "`{callee}` expects at least {fixed} arguments, found {}",
                    args.len()
                );
                self.fail::<()>(expr.pos, message);
            } else {
                self.wrong_argument_count(expr.pos, callee, generic.params.len(), args.len());
            }
            for arg in args {
                self.value(arg, None);
            }
            return None;
        }
        let mut found: Found = wanted
            .iter()
            .cloned()
            .zip(type_args.iter().cloned())
            .collect();
        if type_args.is_empty() {
            self.infer(callee, &generic, args, &mut found)?;
        }
        let mut types = Vec::new();
        for name in wanted {
            let Some(ty) = found.get(name) else {
                let message = format!("cannot tell the type `{name}` of `{callee}`");
                let help = format!("write it out, as `{callee}<number>()`");
                return self.fail_with_help(expr.pos, message, help);
            };
            types.push(ty.clone());
        }
        self.check_bounds(expr.pos, callee, &generic.bounds, &found)?;
        let name = self.generic_copy(&generic, &types, &found);
        let call = ast::Expr {
            pos: expr.pos,
            kind: ExprKind::Call {
                callee: name,
                args: args.clone(),
            },
        };
        self.call(&call)
    }

    /// The copies of generic classes made since the last call get checked too.
    pub(crate) fn adopt_new_types(&mut self) {
        let mut fresh = self.generic_types.take_fresh();
        // A class copy tells the interface copy that it implements it. If that has
        // been checked already, it is too late.
        let missing = self
            .generic_types
            .apply_links(&mut self.pending_types, &mut fresh);
        if !missing.is_empty() {
            let message = "a class that implements a generic interface cannot get its first \
                           copy inside a generic function yet";
            self.fail::<()>(ast::Pos { line: 1, column: 1 }, message);
        }
        self.types.extend(crate::objects::type_infos(&fresh));
        self.pending_types.extend(fresh);
    }

    /// The name of the copy of `generic` for these types, asking for it if it is
    /// new.
    fn generic_copy(&mut self, generic: &ast::Function, types: &[Type], found: &Found) -> String {
        let parts: Vec<String> = types.iter().map(|ty| mangled(&type_name(ty))).collect();
        let name = format!("{}__{}", generic.name, parts.join("__"));
        if self.instances.insert(name.clone()) {
            let mut copy = ast::instance(generic, name.clone(), found);
            if tsrs_frontend::ast::function_has_bad_key(&copy) {
                let shown: Vec<String> = types.iter().map(type_name).collect();
                let message = format!(
                    "`{}<{}>` cannot be made: a key of a `Map` or a member of a `Set` must be a \
                     string, a number, a boolean or an object",
                    generic.name,
                    shown.join(", ")
                );
                self.fail::<()>(generic.pos, message);
            }
            // `Box<T>` is `Box<number>` now, and needs its own class.
            self.generic_types.function(&mut copy);
            self.adopt_new_types();
            self.signatures.insert(name.clone(), signature_of(&copy));
            self.pending.push(copy);
        }
        name
    }

    /// Works out the type parameters from the arguments. The arguments are only
    /// looked at here: the call checks them again against the copy's parameters.
    pub(crate) fn infer(
        &mut self,
        callee: &str,
        generic: &ast::Function,
        args: &[ast::Expr],
        found: &mut Found,
    ) -> Option<()> {
        let mut arrows = Vec::new();
        // Arguments that say nothing alone, such as `[]`: the others may decide.
        let mut later = Vec::new();
        for (param_ty, arg) in paired(generic, args) {
            if matches!(arg.kind, ExprKind::Arrow(_)) {
                arrows.push((param_ty, arg));
                continue;
            }
            let errors = self.errors.len();
            let checked = self.value(arg, None);
            self.errors.truncate(errors);
            let Some(checked) = checked else {
                later.push((param_ty, arg));
                continue;
            };
            let ty = literal_as_number(arg, checked.ty);
            self.unify(callee, &param_ty, &ty, arg.pos, found)?;
        }
        for (param, arg) in later {
            // With every type parameter in it known, the call checks it against
            // the copy's parameter, which says what is wrong if anything is.
            if ast::substituted(&param, found).has_param() {
                self.value(arg, None);
                return None;
            }
        }
        // An arrow function says its own types, which tell more than its body.
        for (param, arg) in arrows {
            let ExprKind::Arrow(arrow) = &arg.kind else {
                continue;
            };
            let expected = ast::substituted(&param, found);
            let returns = match &arrow.return_type {
                Some(returns) => returns.clone(),
                None => match self.arrow_result(arrow, &expected) {
                    Some(returns) => returns,
                    None => {
                        let message = "an arrow function passed to a generic function needs its \
                                       return type written";
                        return self.fail_with_help(
                            arg.pos,
                            message,
                            "as in `(x: number): string => ...`",
                        );
                    }
                },
            };
            let mut params = Vec::new();
            for (at, written) in arrow.params.iter().enumerate() {
                let ty = if arrow.untyped.contains(&written.id) {
                    match &expected {
                        Type::Function { params, .. } if at < params.len() => params[at].clone(),
                        _ => written.ty.clone(),
                    }
                } else {
                    written.ty.clone()
                };
                params.push(ty);
            }
            let function = Type::Function {
                params,
                returns: Box::new(returns),
            };
            self.unify(callee, &param, &function, arg.pos, found)?;
        }
        Some(())
    }

    /// What an arrow function with no written result type gives, worked out from its
    /// body once the types of its parameters are known. Nothing is kept: the call
    /// checks the arrow again against the copy.
    fn arrow_result(&mut self, arrow: &ast::Arrow, expected: &Type) -> Option<Type> {
        let Type::Function { params, .. } = expected else {
            return None;
        };
        if params.iter().any(|p| p.has_param()) {
            return None;
        }
        let errors = self.errors.len();
        let context = Context {
            params: params.clone(),
            returns: None,
        };
        let checked = self.arrow(arrow, context);
        self.errors.truncate(errors);
        match checked?.ty {
            Type::Function { returns, .. } if !returns.has_param() => Some(*returns),
            _ => None,
        }
    }

    /// Makes `param` and `arg` the same type by deciding what the type parameters
    /// in `param` stand for.
    fn unify(
        &mut self,
        callee: &str,
        param: &Type,
        arg: &Type,
        pos: Pos,
        found: &mut Found,
    ) -> Option<()> {
        let mut again = |checker: &mut Checker, param: &Type, arg: &Type| {
            checker.unify(callee, param, arg, pos, found)
        };
        match (param, arg) {
            (Type::Param(name), _) => match found.get(name) {
                None => {
                    found.insert(name.clone(), arg.clone());
                    Some(())
                }
                Some(known) if known == arg => Some(()),
                Some(known) => {
                    let message = format!(
                        "type argument `{name}` of `{callee}` is `{}`, but this is a `{}`",
                        type_name(known),
                        type_name(arg)
                    );
                    self.fail(pos, message)
                }
            },
            // `Box<T>` against the copy `Box__number`: `T` is `number`.
            (Type::Applied(name, params), Type::Object(copy)) => {
                let made = self.generic_types.made_from(copy);
                let Some((made_name, args)) = made.map(|(n, a)| (n.to_string(), a.to_vec())) else {
                    let message = format!("expected `{}`, found `{copy}`", type_name(param));
                    return self.fail(pos, message);
                };
                if &made_name != name {
                    let message = format!("expected `{}`, found `{copy}`", type_name(param));
                    return self.fail(pos, message);
                }
                for (p, a) in params.iter().zip(&args) {
                    again(self, p, a)?;
                }
                Some(())
            }
            // `Ok<T> | Err` against `Err | Ok__number`: each generic member is
            // matched with the copy of the same declaration.
            (Type::Union(members), Type::Tagged(names)) => {
                for member in members {
                    let Type::Applied(from, _) = member else {
                        continue;
                    };
                    let copy = names.iter().find(|name| {
                        self.generic_types
                            .made_from(name)
                            .is_some_and(|(made, _)| made == from)
                    });
                    let Some(copy) = copy else {
                        let message = format!(
                            "expected `{}`, found `{}`",
                            type_name(param),
                            type_name(arg)
                        );
                        return self.fail(pos, message);
                    };
                    again(self, member, &Type::Object(copy.clone()))?;
                }
                Some(())
            }
            (Type::Array(p, _), Type::Array(a, _))
            | (Type::Nullable(p, _), Type::Nullable(a, _))
            | (Type::Set(p), Type::Set(a))
            | (Type::Record(p, _), Type::Record(a, _))
            | (Type::WeakRef(p), Type::WeakRef(a)) => again(self, p, a),
            (Type::Map(pk, pv), Type::Map(ak, av)) => {
                again(self, pk, ak)?;
                again(self, pv, av)
            }
            (Type::Tuple(p), Type::Tuple(a)) if p.len() == a.len() => {
                for (p, a) in p.iter().zip(a) {
                    again(self, p, a)?;
                }
                Some(())
            }
            (
                Type::Function {
                    params: pp,
                    returns: pr,
                },
                Type::Function {
                    params: ap,
                    returns: ar,
                },
            ) if pp.len() == ap.len() => {
                for (p, a) in pp.iter().zip(ap) {
                    again(self, p, a)?;
                }
                again(self, pr, ar)
            }
            // Nothing to learn, and the call will say if they do not fit.
            (p, _) if !p.has_param() => Some(()),
            (p, a) => {
                let message = format!("expected `{}`, found `{}`", type_name(p), type_name(a));
                self.fail(pos, message)
            }
        }
    }
}

/// A whole number written out is a `number` for a type parameter, as it is for a
/// variable that writes no type: `same(1, 2.5)` has to work.
fn literal_as_number(arg: &ast::Expr, ty: Type) -> Type {
    match (&arg.kind, ty) {
        (ExprKind::Number(_), Type::I32) => Type::Number,
        (ExprKind::Array(items), Type::Array(item, access))
            if *item == Type::I32
                && items
                    .iter()
                    .all(|item| matches!(item.kind, ExprKind::Number(_))) =>
        {
            Type::Array(Box::new(Type::Number), access)
        }
        (_, ty) => ty,
    }
}

/// A type as part of the name of a function: letters, digits and `_`.
pub(crate) fn mangled(written: &str) -> String {
    written
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Each argument with the type of the parameter it fills. Those that fill the rest
/// parameter `...items: T[]` go with `T`, and a spread `...list` with `T[]`, as the
/// list inside it.
fn paired<'a>(generic: &ast::Function, args: &'a [ast::Expr]) -> Vec<(Type, &'a ast::Expr)> {
    let rest = generic.params.last().filter(|param| param.rest);
    let fixed = generic.params.len() - usize::from(rest.is_some());
    let mut pairs = Vec::new();
    for (at, arg) in args.iter().enumerate() {
        match (generic.params.get(at), rest) {
            (Some(param), _) if at < fixed => pairs.push((param.ty.clone(), arg)),
            (_, Some(rest)) => match &arg.kind {
                ExprKind::Spread(inner) => pairs.push((rest.ty.clone(), &**inner)),
                _ => {
                    let item = match &rest.ty {
                        Type::Array(item, _) => (**item).clone(),
                        other => other.clone(),
                    };
                    pairs.push((item, arg));
                }
            },
            _ => {}
        }
    }
    pairs
}
