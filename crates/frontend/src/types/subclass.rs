//! A class that extends another: it gets a copy of what the base has, and is
//! also the interface that the base makes.
//!
//! Copying keeps every method one plain method of one class, so `this.speak()`
//! in a copy means the `speak` of the class that was made. What takes a `Dog`
//! for an `Animal` is the interface `Animal`, which every class that extends it
//! implements (see `implements`).

use crate::ast::AssignOp;
use crate::ast::rewrite::Rewrite;
use crate::ast::{
    Annotation, Expr, ExprKind, Field, Method, Stmt, StmtKind, Type, TypeDecl, TypeKind, type_name,
};
use crate::lower::Lowered;
use crate::lower::Lowerer;
use oxc_ast::ast as js;
use oxc_span::GetSpan;

/// What overrides what: a method by its name, an accessor by what it reaches.
fn key(method: &Method) -> (String, Option<bool>) {
    match &method.accessor {
        Some(accessor) => (accessor.property.clone(), Some(accessor.setter)),
        None => (method.function.name.clone(), None),
    }
}

impl Lowerer {
    /// Gives every arrow function in what is copied a number of its own.
    fn renumber(&mut self, mut visit: impl FnMut(&mut Rewrite)) {
        let mut count = self.arrow_count;
        visit(&mut Rewrite {
            binding: &mut |_, _| {},
            arrow: &mut |id| {
                *id = count;
                count += 1;
            },
        });
        self.arrow_count = count;
    }

    /// Puts what `parent` has into `declaration`, under what it declares itself.
    pub(crate) fn extend(
        &mut self,
        node: &js::Class,
        declaration: &mut TypeDecl,
        parent: &str,
        written: &str,
    ) -> Lowered<()> {
        let mut base = self.lowered_classes[parent].clone();
        let base_written = self.renamed.written(parent).to_string();
        if base
            .methods
            .iter()
            .any(|m| !m.function.type_params.is_empty())
        {
            let message = "a method of a class that others extend cannot have type parameters yet";
            return Err(self.error(node.span, message));
        }
        self.renumber(|rewrite| {
            for field in &mut base.fields {
                if let Some(initializer) = &mut field.initializer {
                    rewrite.expr(initializer);
                }
            }
            for method in &mut base.methods {
                rewrite.function(&mut method.function);
            }
            if let Some(constructor) = &mut base.constructor {
                rewrite.function(constructor);
            }
        });
        let wrong = |this: &Self, what: String| {
            let message = format!("class `{written}` incorrectly extends `{base_written}`: {what}");
            this.error(node.span, message)
        };

        let mut fields = base.fields.clone();
        for own in std::mem::take(&mut declaration.fields) {
            if base
                .methods
                .iter()
                .any(|m| key(m) == (own.name.clone(), None))
            {
                return Err(wrong(self, format!("`{}` is a method there", own.name)));
            }
            match fields.iter_mut().find(|have| have.name == own.name) {
                Some(have) if have.ty != own.ty => {
                    let what = format!(
                        "property `{}` is `{}`, not `{}`",
                        own.name,
                        type_name(&own.ty),
                        type_name(&have.ty)
                    );
                    return Err(wrong(self, what));
                }
                Some(have) => *have = own,
                None => fields.push(own),
            }
        }
        declaration.fields = fields;

        let own = std::mem::take(&mut declaration.methods);
        for own in &own {
            if base
                .fields
                .iter()
                .any(|f| Some(&f.name) == Some(&own.function.name))
            {
                return Err(wrong(
                    self,
                    format!("`{}` is a property there", own.function.name),
                ));
            }
        }
        let mut methods: Vec<Method> = base
            .methods
            .iter()
            .filter(|inherited| !own.iter().any(|m| key(m) == key(inherited)))
            .cloned()
            .collect();
        // A method that returns `this` returns the subclass, for the one that has it.
        let this_type = if self.type_params.is_empty() {
            Type::Object(written.to_string())
        } else {
            let params = self.type_params.iter().cloned().map(Type::Param).collect();
            Type::Applied(written.to_string(), params)
        };
        for method in &mut methods {
            let name = method.function.name.clone();
            if self
                .this_methods
                .contains(&(parent.to_string(), name.clone()))
            {
                method.function.return_type = this_type.clone();
                self.this_methods
                    .insert((declaration.name.clone(), name.clone()));
                self.this_methods.insert((written.to_string(), name));
            }
        }
        // What the new methods reach through `super`: the base's own, kept under
        // another name.
        let mut called = std::mem::take(&mut self.super_calls);
        called.sort();
        called.dedup();
        for name in called {
            let found = base
                .methods
                .iter()
                .find(|m| m.accessor.is_none() && m.function.name == name)
                .expect("checked where `super.name` was written");
            let mut helper = found.clone();
            helper.private = true;
            helper.function.name = format!("__super_{parent}_{name}");
            methods.push(helper);
        }
        methods.extend(own);
        declaration.methods = methods;

        if declaration.constructor.is_none() {
            // `constructor(...same) { super(...same); }`
            declaration.constructor = base.constructor.clone();
            if let Some(ids) = self.ctor_ids.get(parent).copied() {
                self.ctor_ids.insert(declaration.name.clone(), ids);
            }
        }
        Ok(())
    }

    /// The interface that a class that others extend is seen as: what it has
    /// that anyone may use.
    pub(crate) fn base_interface(
        &self,
        node: &js::Class,
        class: &TypeDecl,
        name: &str,
        parent: Option<&str>,
    ) -> Lowered<TypeDecl> {
        let mut fields: Vec<Field> = class
            .fields
            .iter()
            .filter(|field| !field.private)
            .map(|field| Field {
                initializer: None,
                ..field.clone()
            })
            .collect();
        // A getter and a setter are one property of the interface: read-only
        // without a setter.
        for method in class.methods.iter().filter(|method| !method.private) {
            let Some(accessor) = &method.accessor else {
                continue;
            };
            if fields.iter().any(|field| field.name == accessor.property) {
                continue;
            }
            let setter = class.methods.iter().any(|m| {
                !m.private
                    && m.accessor
                        .as_ref()
                        .is_some_and(|a| a.setter && a.property == accessor.property)
            });
            let ty = if accessor.setter {
                method.function.params.first().map(|p| p.ty.clone())
            } else {
                Some(method.function.return_type.clone())
            };
            let Some(ty) = ty else { continue };
            fields.push(Field {
                name: accessor.property.clone(),
                ty,
                pos: method.function.pos,
                readonly: !setter,
                private: false,
                initializer: None,
            });
        }
        for method in class
            .methods
            .iter()
            .filter(|method| !method.private && method.accessor.is_none())
        {
            let function = &method.function;
            let unsupported = if function.return_type == Type::Never {
                Some("a method of a class that others extend cannot return `never` yet")
            } else if function
                .params
                .iter()
                .any(|p| p.default.is_some() || p.rest)
            {
                Some(
                    "a method of a class that others extend cannot have default or rest parameters yet",
                )
            } else {
                None
            };
            if let Some(message) = unsupported {
                return Err(self.error(node.span, message));
            }
            fields.push(Field {
                name: function.name.clone(),
                ty: Type::Function {
                    params: function.params.iter().map(|p| p.ty.clone()).collect(),
                    returns: Box::new(function.return_type.clone()),
                },
                pos: function.pos,
                readonly: false,
                private: false,
                initializer: None,
            });
        }
        self.abstract_fields(name, &mut fields);
        Ok(TypeDecl {
            type_params: Vec::new(),
            bounds: Vec::new(),
            parents: parent.map(str::to_string).into_iter().collect(),
            implements: Vec::new(),
            implements_applied: Vec::new(),
            implementors: Vec::new(),
            error: None,
            name: name.to_string(),
            kind: TypeKind::Interface,
            tag: None,
            tag_field: "kind".to_string(),
            tag_boolean: false,
            pos: class.pos,
            fields,
            constructor: None,
            methods: Vec::new(),
        })
    }

    /// Ends a class: what it implements, what the classes that extend it will
    /// copy, and its interface if it is one that others extend.
    pub(crate) fn seal(
        &mut self,
        node: &js::Class,
        written: &str,
        parent: Option<&str>,
        mut class: TypeDecl,
        own_interfaces: Vec<String>,
    ) -> Lowered<TypeDecl> {
        let mut all = parent
            .and_then(|parent| self.class_interfaces.get(parent).cloned())
            .unwrap_or_default();
        for interface in own_interfaces {
            if !all.contains(&interface) {
                all.push(interface);
            }
        }
        self.lowered_classes
            .insert(written.to_string(), class.clone());
        let is_base = self.bases.contains(written);
        let mut implements: Vec<String> = Vec::new();
        implements.extend(is_base.then(|| written.to_string()));
        implements.extend(parent.map(str::to_string));
        for interface in &all {
            if !implements.contains(interface) {
                implements.push(interface.clone());
            }
        }
        class.implements = implements;
        self.class_interfaces.insert(written.to_string(), all);
        if is_base {
            let interface = self.base_interface(node, &class, written, parent)?;
            self.extra_types.push(interface);
        }
        Ok(class)
    }

    /// `super(arguments);` as the first statement of a constructor: what the
    /// constructor of the base does, in place, with its parameters made
    /// variables.
    pub(crate) fn super_call(
        &mut self,
        node: &js::CallExpression,
        first: bool,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let Some(parent) = self.base_of_current.clone() else {
            if self
                .current_class
                .as_ref()
                .is_some_and(|class| self.error_classes.contains_key(class))
            {
                return self.error_super_call(node, first, out);
            }
            let message = "`super` can only be used in a class that extends another";
            return Err(self.error(node.span, message));
        };
        if !first {
            let message = "`super(...)` can only be the first statement of a constructor";
            return Err(self.error(node.span, message));
        }
        let written = self.renamed.written(&parent).to_string();
        let args = self.arguments(&node.arguments)?;
        let constructor = self.lowered_classes[&parent].constructor.clone();
        let wanted = constructor.as_ref().map_or(0, |c| c.params.len());
        if args.len() != wanted {
            let s = if wanted == 1 { "" } else { "s" };
            let message = format!(
                "`{written}` expects {wanted} argument{s}, found {}",
                args.len()
            );
            return Err(self.error(node.span, message));
        }
        self.super_done = true;
        let Some(constructor) = constructor else {
            return Ok(());
        };
        if constructor.params.iter().any(|param| param.rest) {
            let message = "a constructor with a rest parameter cannot be called with `super` yet";
            return Err(self.error(node.span, message));
        }
        // Its variables are those below `limit`, and keep their numbers; those of
        // this constructor start after. Their names would meet those here.
        let limit = self.ctor_ids[&parent];
        let prefix = format!("__{parent}_");
        let start = out.len();
        for (param, value) in constructor.params.iter().zip(args) {
            out.push(Stmt {
                pos: value.pos,
                kind: StmtKind::Let {
                    id: param.id,
                    name: param.name.clone(),
                    ty: Annotation::Written(param.ty.clone()),
                    value,
                },
            });
        }
        out.extend(constructor.body.iter().cloned());
        let mut count = self.arrow_count;
        Rewrite {
            binding: &mut |id, name| {
                if id < limit {
                    name.insert_str(0, &prefix);
                }
            },
            arrow: &mut |id| {
                *id = count;
                count += 1;
            },
        }
        .stmts(&mut out[start..]);
        self.arrow_count = count;
        self.reassigned
            .extend(constructor.reassigned.iter().copied());
        self.captured.extend(constructor.captured.iter().copied());
        self.assigned_by_closures
            .extend(constructor.assigned_by_closures.iter().copied());
        Ok(())
    }

    /// `super(message);` of a class that extends `Error`: it sets `message`.
    fn error_super_call(
        &mut self,
        node: &js::CallExpression,
        first: bool,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        if !first {
            let message = "`super(...)` can only be the first statement of a constructor";
            return Err(self.error(node.span, message));
        }
        if node.arguments.len() > 1 {
            let message = "`super(...)` of a class that extends `Error` takes the message only";
            return Err(self.error(node.span, message));
        }
        self.super_done = true;
        let args = self.arguments(&node.arguments)?;
        if let Some(value) = args.into_iter().next() {
            let pos = value.pos;
            out.push(Stmt {
                pos,
                kind: StmtKind::AssignField {
                    object: Expr {
                        pos,
                        kind: ExprKind::This,
                    },
                    field: "message".to_string(),
                    op: AssignOp::Set,
                    value,
                },
            });
        }
        Ok(())
    }

    /// `super.method(arguments)`: the method of the base, which a method of the
    /// same name here hides, kept under another name.
    pub(crate) fn super_method(
        &mut self,
        node: &js::CallExpression,
        member: &js::StaticMemberExpression,
    ) -> Lowered<ExprKind> {
        let name = member.property.name.as_str();
        let parent = self.super_base(member)?;
        let found = self.lowered_classes[&parent]
            .methods
            .iter()
            .any(|m| m.accessor.is_none() && m.function.name == name);
        if !found {
            return Err(self.only_methods(member));
        }
        self.super_calls.push(name.to_string());
        let args = self.spreadable(&node.arguments)?;
        let pos = self.position(member.object.span());
        let this = self.this(member.object.span())?;
        Ok(ExprKind::MethodCall {
            object: Box::new(Expr { pos, kind: this }),
            method: format!("__super_{parent}_{name}"),
            args,
        })
    }

    /// The class that `super` means, if there is one.
    fn super_base(&self, member: &js::StaticMemberExpression) -> Lowered<String> {
        self.base_of_current.clone().ok_or_else(|| {
            let message = "`super` can only be used in a class that extends another";
            self.error(member.span, message)
        })
    }

    /// `super.name` that is not a call.
    pub(crate) fn super_member(&self, member: &js::StaticMemberExpression) -> Lowered<ExprKind> {
        self.super_base(member)?;
        Err(self.only_methods(member))
    }

    fn only_methods(&self, member: &js::StaticMemberExpression) -> crate::diagnostic::Diagnostic {
        let name = member.property.name.as_str();
        let message =
            format!("`super.{name}`: only methods of the base class can be called through `super`");
        self.error(member.span, message)
    }
}
