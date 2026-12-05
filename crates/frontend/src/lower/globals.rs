//! Variables declared at the top of a file.

use crate::ast::{Annotation, Expr, ExprKind, Stmt, StmtKind};
use crate::lower::{Binding, GlobalName, Lowered, Lowerer};
use crate::statements::bound_names;
use oxc_ast::ast::{self as js, BindingPattern, VariableDeclarationKind};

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
            if !matches!(declarator.id, BindingPattern::BindingIdentifier(_)) && !constant {
                let message = "destructuring at the top level needs `const`";
                return Err(self
                    .error(declarator.span, message)
                    .with_help("write `const { a, b } = value;`, or one `let` for each name"));
            }
            for id in bound_names(&declarator.id) {
                self.declare_global(id, constant)?;
            }
        }
        Ok(())
    }

    /// One name at the top of the file.
    fn declare_global(&mut self, id: &js::BindingIdentifier, constant: bool) -> Lowered<()> {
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
        Ok(())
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
        let (program_name, _) = self.global_named(name).expect("it is one");
        let program_name = program_name.to_string();
        self.global_value(name, program_name, global, span)
    }

    /// The value of the variable `program_name`, which this code calls `name`.
    pub(crate) fn global_value(
        &mut self,
        name: &str,
        program_name: String,
        global: GlobalName,
        span: oxc_span::Span,
    ) -> Lowered<ExprKind> {
        self.require_ready(name, global, span)?;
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
