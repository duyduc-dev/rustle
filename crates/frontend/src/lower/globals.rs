//! Variables declared at the top of a file.

use crate::ast::{
    Annotation, AssignOp, Expr, ExprKind, Function, Global, Pos, Stmt, StmtKind, Type, TypeKind,
};
use crate::lower::{Binding, GlobalName, Initials, Lowered, Lowerer};
use oxc_ast::ast::{self as js, BindingPattern, VariableDeclarationKind};
use oxc_span::GetSpan;
use std::collections::HashMap;

/// The name of the function that gives the variables their first values.
const INITIALIZER: &str = "__init_globals";

impl Lowerer {
    /// Records the names, so that functions can use them.
    pub(crate) fn declare_globals(&mut self, node: &js::VariableDeclaration) -> Lowered<()> {
        let constant = match node.kind {
            VariableDeclarationKind::Const => true,
            VariableDeclarationKind::Let => false,
            _ => return Err(self.error(node.span, "use `const` or `let`")),
        };
        if node.declare {
            return Err(self.error(node.span, "`declare` is not supported"));
        }
        for declarator in &node.declarations {
            let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                return Err(self.error(declarator.span, "destructuring is not supported yet"));
            };
            let name = id.name.as_str();
            self.check_name(name, id.span)?;
            let program_name = self.claim(name);
            if self.function_names.contains(&program_name) {
                return Err(self.error(id.span, format!("`{name}` is declared twice")));
            }
            let global = GlobalName {
                constant,
                ready: false,
            };
            if self.globals.insert(program_name.clone(), global).is_some() {
                return Err(self.error(id.span, format!("`{name}` is declared twice")));
            }
            let values = &mut self.file_mut().values;
            values.insert(name.to_string(), program_name);
        }
        Ok(())
    }

    /// The variables with their types, and the function that gives them their
    /// first values. Each may use only those before it. With each declaration
    /// comes the file it is in.
    pub(crate) fn lower_globals(
        &mut self,
        declarations: &[(usize, &js::VariableDeclaration)],
    ) -> Lowered<(Vec<Global>, Option<Function>, Initials)> {
        let mut globals = Vec::new();
        let mut body = Vec::new();
        let mut initials = Initials::default();
        let Some(&(first_file, first)) = declarations.first() else {
            return Ok((globals, None, initials));
        };
        self.current = first_file;
        let pos = self.position(first.span);
        // The initializers are the body of a function of their own.
        self.in_initializer = true;
        self.begin_function();
        self.scopes.push(HashMap::new());
        let declarators = declarations
            .iter()
            .flat_map(|&(file, node)| node.declarations.iter().map(move |one| (file, one)));
        for (file, declarator) in declarators {
            self.current = file;
            let BindingPattern::BindingIdentifier(id) = &declarator.id else {
                unreachable!("`declare_globals` has rejected anything else");
            };
            let written = id.name.as_str();
            let name = self.own_name(written);
            // As in TS, a class takes the name for values too. An interface
            // does not. Which types are classes is known by now.
            if self.types.get(&name) == Some(&TypeKind::Class) {
                return Err(self.error(id.span, format!("`{written}` is declared twice")));
            }
            let ty = match &declarator.type_annotation {
                Some(annotation) => {
                    let ty = self.value_type(&annotation.type_annotation)?;
                    self.global_types.insert(name.clone(), ty.clone());
                    Annotation::Written(ty)
                }
                None => Annotation::FromValue {
                    constant: self.globals[&name].constant,
                },
            };
            let Some(init) = &declarator.init else {
                let message = format!("variable `{written}` needs an initial value");
                return Err(self.error(id.span, message));
            };
            let pos = self.position(init.span());
            self.initializer_calls = false;
            let value = self.expression(init)?;
            let place = (file, declarator.span.start);
            initials.places.push(place);
            if self.initializer_calls {
                initials.calling.push(place);
            }
            if let Some(global) = self.globals.get_mut(&name) {
                global.ready = true;
            }
            body.push(Stmt {
                pos,
                kind: StmtKind::AssignGlobal {
                    name: name.clone(),
                    op: AssignOp::Set,
                    value,
                },
            });
            globals.push(Global { name, ty });
        }
        self.scopes.pop();
        self.in_initializer = false;
        let mut initializer = self.empty_initializer(pos);
        initializer.body = body;
        Ok((globals, Some(initializer), initials))
    }

    /// The function that gives the variables their first values, with nothing in
    /// it yet.
    pub(crate) fn empty_initializer(&self, pos: Pos) -> Function {
        Function {
            name: INITIALIZER.to_string(),
            exported: false,
            params: Vec::new(),
            return_type: Type::Void,
            body: Vec::new(),
            pos,
            reassigned: self.reassigned.clone(),
            captured: self.captured.clone(),
            assigned_by_closures: self.assigned_by_closures.clone(),
        }
    }

    /// The variable at the top of a file that `name` means here, if no local
    /// one hides it.
    pub(crate) fn global(&self, name: &str) -> Option<GlobalName> {
        if self.find(name).is_some() {
            return None;
        }
        self.global_named(name).map(|(_, global)| global)
    }

    /// A use of a variable at the top of the file.
    ///
    /// A function that uses a constant begins by copying it into a local
    /// constant of the same name. A check can then narrow it, as TS does: it
    /// never changes. A variable declared with `let` is read each time.
    pub(crate) fn global_read(
        &mut self,
        name: &str,
        global: GlobalName,
        span: oxc_span::Span,
    ) -> Lowered<ExprKind> {
        self.require_ready(name, global, span)?;
        let (program_name, _) = self.global_named(name).expect("it is one");
        let program_name = program_name.to_string();
        // While the first values are being given, some are still missing.
        if !global.constant || self.in_initializer {
            return Ok(ExprKind::Global(program_name));
        }
        let id = self.next_id;
        self.next_id += 1;
        // The first scope is the function's own, around all others.
        let binding = Binding {
            id,
            is_const: true,
            initialized: true,
        };
        self.scopes[0].insert(name.to_string(), binding);
        // The copy gets the type of what it copies, if that wrote none.
        let ty = match self.global_types.get(&program_name) {
            Some(ty) => Annotation::Written(ty.clone()),
            None => Annotation::FromValue { constant: true },
        };
        let pos = self.position(span);
        self.copies.push(Stmt {
            pos,
            kind: StmtKind::Let {
                id,
                name: name.to_string(),
                ty,
                value: Expr {
                    pos,
                    kind: ExprKind::Global(program_name),
                },
            },
        });
        self.note_use(name);
        Ok(ExprKind::Variable {
            id,
            name: name.to_string(),
        })
    }

    /// Reports a use of a variable that has no value yet.
    pub(crate) fn require_ready(
        &self,
        name: &str,
        global: GlobalName,
        span: oxc_span::Span,
    ) -> Lowered<()> {
        if global.ready {
            return Ok(());
        }
        Err(self.error(span, format!("`{name}` is used before its declaration")))
    }
}
