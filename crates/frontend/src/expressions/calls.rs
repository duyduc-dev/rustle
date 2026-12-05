//! Calls.

use crate::ast::DomOp;
use crate::ast::Expr;
use crate::ast::ExprKind;
use crate::ast::StorageAction;
use crate::expressions::query_method;
use crate::lower::DOCUMENT_HELP;
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast::{self as js, Expression};
use oxc_span::GetSpan;

impl Lowerer {
    pub(crate) fn call(&mut self, node: &js::CallExpression) -> Lowered<ExprKind> {
        if node.optional {
            // What stands before `?.(` has been found to be there.
            let Some(kind) = self.substitute(node.callee.span()) else {
                return Err(self.error(node.span, "`?.()` cannot be used here"));
            };
            let pos = self.position(node.callee.span());
            return Ok(ExprKind::Apply {
                callee: Box::new(Expr { pos, kind }),
                args: self.arguments(&node.arguments)?,
            });
        }
        match &node.callee {
            Expression::Super(_) => {
                let message = "`super(...)` can only be the first statement of a constructor";
                return Err(self.error(node.span, message));
            }
            Expression::StaticMemberExpression(member)
                if matches!(member.object, Expression::Super(_)) =>
            {
                return self.super_method(node, member);
            }
            _ => {}
        }
        if let Expression::Identifier(id) = &node.callee
            && id.name.as_str() == "RegExp"
            && self.find("RegExp").is_none()
            && !self.has_type("RegExp")
        {
            return Err(self.error(node.span, "`RegExp` is a class: write `new RegExp(...)`"));
        }
        if let Expression::Identifier(id) = &node.callee
            && id.name.as_str() == "Date"
            && self.find("Date").is_none()
            && !self.has_type("Date")
        {
            return Err(self.error(node.span, "`Date` is a class: write `new Date(...)`"));
        }
        if let Expression::StaticMemberExpression(member) = &node.callee
            && matches!(&member.object, Expression::Identifier(id) if id.name.as_str() == "Date")
            && self.find("Date").is_none()
            && !self.has_type("Date")
        {
            let name = member.property.name.as_str();
            return match name {
                "now" if node.arguments.is_empty() => Ok(ExprKind::DateNow),
                "now" => Err(self.error(node.span, "`Date.now()` takes no arguments")),
                "UTC" | "parse" => Ok(ExprKind::DateStatic {
                    name: name.to_string(),
                    args: self.arguments(&node.arguments)?,
                }),
                _ => {
                    let message = format!(
                        "`Date.{name}` is not supported: `Date` offers `now`, `UTC` and `parse`"
                    );
                    Err(self.error(node.span, message))
                }
            };
        }
        let query = match &node.callee {
            Expression::StaticMemberExpression(member) if !member.optional => {
                query_method(member.property.name.as_str()).map(|all| (member, all))
            }
            _ => None,
        };
        if let Some((member, all)) = query {
            if self.is_document(&member.object) {
                return self.query(node, None, all);
            }
            if node.type_arguments.is_some() {
                return self.query(node, Some(&member.object), all);
            }
        }
        // `first<number>(items)` names the types of a generic function.
        let generic = matches!(&node.callee, Expression::Identifier(id)
            if self.find(id.name.as_str()).is_none()
                && self
                    .function_named(id.name.as_str())
                    .is_some_and(|name| self.generic_functions.contains(&name)));
        if node.type_arguments.is_some()
            && !generic
            && let Expression::StaticMemberExpression(member) = &node.callee
            && !member.optional
            && member.property.name.as_str() != "closest"
            && !self.is_special_object(&member.object, member.property.name.as_str())
        {
            return self.generic_method_call(node, member);
        }
        if node.type_arguments.is_some() && !generic {
            if let Expression::StaticMemberExpression(member) = &node.callee
                && member.property.name.as_str() == "closest"
                && !member.optional
            {
                return self.closest_of(node, &member.object);
            }
            return Err(self.error(node.span, "generic calls are not supported yet"));
        }
        match &node.callee {
            // A variable that holds a function is called like any other value.
            Expression::Identifier(callee)
                if self.find(callee.name.as_str()).is_none()
                    && self.global(callee.name.as_str()).is_none() =>
            {
                self.named_call(node, callee)
            }
            // `window.setTimeout(...)` is `setTimeout(...)`.
            Expression::StaticMemberExpression(member)
                if !member.optional
                    && self.is_window(&member.object)
                    && self.timer(member.property.name.as_str()).is_some() =>
            {
                let op = self
                    .timer(member.property.name.as_str())
                    .expect("checked above");
                self.uses_dom.set(true);
                Ok(ExprKind::Document {
                    op,
                    args: self.arguments(&node.arguments)?,
                })
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.storage_area(&member.object).is_some() =>
            {
                let session = self.storage_area(&member.object).unwrap_or(false);
                let action = match member.property.name.as_str() {
                    "getItem" => StorageAction::Get,
                    "setItem" => StorageAction::Set,
                    "removeItem" => StorageAction::Remove,
                    "clear" => StorageAction::Clear,
                    other => {
                        let name = if session {
                            "sessionStorage"
                        } else {
                            "localStorage"
                        };
                        return Err(self
                            .error(member.span, format!("`{name}.{other}` is not supported"))
                            .with_help(
                                "storage supports `getItem`, `setItem`, `removeItem` and `clear`",
                            ));
                    }
                };
                self.uses_dom.set(true);
                Ok(ExprKind::Document {
                    op: DomOp::Storage { action, session },
                    args: self.arguments(&node.arguments)?,
                })
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_document(&member.object) =>
            {
                let op = match member.property.name.as_str() {
                    "getElementById" => DomOp::GetElementById,
                    "createElement" => DomOp::CreateElement,
                    other => {
                        return Err(self
                            .error(member.span, format!("`document.{other}` is not supported"))
                            .with_help(DOCUMENT_HELP));
                    }
                };
                self.uses_dom.set(true);
                Ok(ExprKind::Document {
                    op,
                    args: self.arguments(&node.arguments)?,
                })
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_array_object(&member.object) =>
            {
                self.array_from(node, member.property.name.as_str())
            }
            Expression::StaticMemberExpression(member)
                if !member.optional
                    && member.property.name.as_str() == "fill"
                    && self.is_sized_array(&member.object) =>
            {
                self.array_fill(node, &member.object)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_console(&member.object) =>
            {
                self.console_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_number_object(&member.object) =>
            {
                self.number_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_string_object(&member.object) =>
            {
                self.string_object_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_json(&member.object) =>
            {
                self.json_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_object_global(&member.object) =>
            {
                self.object_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional && self.is_math(&member.object) =>
            {
                self.math_call(member, &node.arguments)
            }
            Expression::StaticMemberExpression(member)
                if !member.optional
                    && self
                        .clock(&member.object, member.property.name.as_str())
                        .is_some() =>
            {
                let func = self.clock(&member.object, member.property.name.as_str());
                Ok(ExprKind::Math {
                    func: func.expect("just checked"),
                    args: self.arguments(&node.arguments)?,
                })
            }
            Expression::StaticMemberExpression(member)
                if !member.optional || self.substitute(member.object.span()).is_some() =>
            {
                let method = member.property.name.as_str();
                if let Some(found) = self.static_member(member)? {
                    return self.static_call(&found, node, member);
                }
                self.check_known_object(&member.object, method)?;
                let object = Box::new(self.expression(&member.object)?);
                // A list may be spread into the rest parameter of a method.
                let args = self.spreadable(&node.arguments)?;
                // `a.filter((x): x is T => ...)` leaves the items that are `T`: the
                // same `filter`, then the items made `T` (they were `T | null`).
                if method == "filter" && self.is_guard(node.arguments.first()) {
                    let pos = self.position(member.span);
                    let filtered = Expr {
                        pos,
                        kind: ExprKind::MethodCall {
                            object,
                            method: "filter".to_string(),
                            args,
                        },
                    };
                    let present = self
                        .value_arrow(member.span, |_, value| ExprKind::Present(Box::new(value)))?;
                    return Ok(ExprKind::MethodCall {
                        object: Box::new(filtered),
                        method: "map".to_string(),
                        args: vec![Expr { pos, kind: present }],
                    });
                }
                // `a.toSorted(f)` is `a.slice().sort(f)`, and `a.toReversed()` is
                // `a.slice().reverse()`: a copy that is then changed.
                if let Some(changing) = match method {
                    "toSorted" => Some("sort"),
                    "toReversed" => Some("reverse"),
                    _ => None,
                } {
                    let pos = self.position(member.span);
                    let copy = Expr {
                        pos,
                        kind: ExprKind::MethodCall {
                            object,
                            method: "slice".to_string(),
                            args: Vec::new(),
                        },
                    };
                    return Ok(ExprKind::MethodCall {
                        object: Box::new(copy),
                        method: changing.to_string(),
                        args,
                    });
                }
                Ok(ExprKind::MethodCall {
                    object,
                    method: method.to_string(),
                    args,
                })
            }
            // Anything else must be a function value, which the checker verifies.
            callee => Ok(ExprKind::Apply {
                callee: Box::new(self.expression(callee)?),
                args: self.arguments(&node.arguments)?,
            }),
        }
    }
}

impl Lowerer {
    /// Is this a function that says `x is T`: an arrow function that writes it, or
    /// the name of a function that does?
    fn is_guard(&self, argument: Option<&js::Argument>) -> bool {
        match argument {
            Some(js::Argument::ArrowFunctionExpression(arrow)) => {
                arrow.return_type.as_ref().is_some_and(|annotation| {
                    matches!(annotation.type_annotation, js::TSType::TSTypePredicate(_))
                })
            }
            Some(js::Argument::Identifier(id)) => {
                self.find(id.name.as_str()).is_none()
                    && self
                        .file()
                        .values
                        .get(id.name.as_str())
                        .is_some_and(|program_name| self.guard_functions.contains(program_name))
            }
            _ => false,
        }
    }
}
