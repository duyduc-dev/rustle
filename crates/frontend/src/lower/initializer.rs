//! The function that gives the variables of the top level, and `static` fields,
//! their first values, in the order written.

use crate::ast::{
    Annotation, AssignOp, Expr, ExprKind, Function, Global, Pos, Stmt, StmtKind, Type, TypeKind,
};
use crate::lower::{Initial, Initials, Lowered, Lowerer, StaticStep, static_steps};
use crate::statements::bound_names;
use oxc_ast::ast::{self as js, BindingPattern, PropertyKey};
use oxc_span::GetSpan;
use std::collections::HashMap;

/// The name of that function.
const INITIALIZER: &str = "__init_globals";

/// One variable that is to get its first value.
#[derive(Clone, Copy)]
enum One<'a, 'b> {
    Declared(&'b js::VariableDeclarator<'a>),
    /// A `static` field, with its class.
    Static(&'b js::Class<'a>, &'b js::PropertyDefinition<'a>),
    /// A `static { ... }` block, with its class.
    Block(&'b js::Class<'a>, &'b js::StaticBlock<'a>),
    /// A statement written at the top level.
    Run(&'b js::Statement<'a>),
    /// `const { a, b } = value;`: several variables from one value.
    Pattern(&'b js::VariableDeclarator<'a>),
}

/// The variable, its type, its first value and where that is written.
struct Given {
    name: String,
    ty: Annotation,
    value: Expr,
    /// Where the declaration starts.
    start: u32,
}

impl Lowerer {
    /// The variables with their types, and the function that gives them their
    /// first values. Each may use only those before it. With each declaration
    /// comes the file it is in.
    pub(crate) fn lower_globals(
        &mut self,
        declarations: &[(usize, Initial)],
    ) -> Lowered<(Vec<Global>, Option<Function>, Initials)> {
        let mut globals = Vec::new();
        let mut body = Vec::new();
        let mut initials = Initials::default();
        let Some(&(first_file, first)) = declarations.first() else {
            return Ok((globals, None, initials));
        };
        self.current = first_file;
        let pos = self.position(match first {
            Initial::Variables(node) => node.span,
            Initial::Statics(class) => class.span,
            Initial::Run(statement) => statement.span(),
        });
        // The initializers are the body of a function of their own.
        self.in_initializer = true;
        self.begin_function();
        self.scopes.push(HashMap::new());
        for &(file, initial) in declarations {
            let each: Vec<One> = match initial {
                Initial::Variables(node) => node
                    .declarations
                    .iter()
                    .map(|declarator| match declarator.id {
                        BindingPattern::BindingIdentifier(_) => One::Declared(declarator),
                        _ => One::Pattern(declarator),
                    })
                    .collect(),
                Initial::Run(statement) => vec![One::Run(statement)],
                Initial::Statics(class) => static_steps(class)
                    .map(|step| match step {
                        StaticStep::Field(field) => One::Static(class, field),
                        StaticStep::Block(block) => One::Block(class, block),
                    })
                    .collect(),
            };
            for one in each {
                self.current = file;
                self.initializer_calls = false;
                let given = match one {
                    One::Run(statement) => {
                        // It runs where it stands, between the variables.
                        let place = (file, statement.span().start);
                        self.statement(statement, &mut body)?;
                        initials.places.push(place);
                        if self.initializer_calls {
                            initials.calling.push(place);
                        }
                        continue;
                    }
                    One::Pattern(node) => {
                        let place = (file, node.span.start);
                        self.global_pattern(node, &mut body, &mut globals)?;
                        initials.places.push(place);
                        if self.initializer_calls {
                            initials.calling.push(place);
                        }
                        continue;
                    }
                    One::Declared(node) => self.declared_value(node)?,
                    One::Static(class, field) => self.static_first_value(class, field)?,
                    One::Block(class, block) => {
                        let place = (file, block.span.start);
                        let stmt = self.static_block(class, block)?;
                        initials.places.push(place);
                        if self.initializer_calls {
                            initials.calling.push(place);
                        }
                        body.push(stmt);
                        continue;
                    }
                };
                let place = (file, given.start);
                initials.places.push(place);
                if self.initializer_calls {
                    initials.calling.push(place);
                }
                let name = given.name;
                if let Some(global) = self.globals.get_mut(&name) {
                    global.ready = true;
                }
                body.push(Stmt {
                    pos: given.value.pos,
                    kind: StmtKind::AssignGlobal {
                        name: name.clone(),
                        op: AssignOp::Set,
                        value: given.value,
                    },
                });
                globals.push(Global { name, ty: given.ty });
            }
        }
        self.scopes.pop();
        self.in_initializer = false;
        let mut initializer = self.empty_initializer(pos);
        initializer.body = body;
        Ok((globals, Some(initializer), initials))
    }

    /// `const { a, b: c } = value;`: the value is held in a local of the
    /// initializer, each name takes its part there, and the variable of the
    /// file is given the same value.
    fn global_pattern(
        &mut self,
        declarator: &js::VariableDeclarator,
        body: &mut Vec<Stmt>,
        globals: &mut Vec<Global>,
    ) -> Lowered<()> {
        // The names are locals of the initializer, as a pattern needs.
        for id in bound_names(&declarator.id) {
            self.declare(id.name.as_str(), true, id.span)?;
        }
        let mut statements = Vec::new();
        self.destructured(declarator, &mut statements)?;
        let names: Vec<String> = bound_names(&declarator.id)
            .iter()
            .map(|id| id.name.to_string())
            .collect();
        for statement in statements {
            let given = match &statement.kind {
                StmtKind::Part { id, name, .. } if names.contains(name) => {
                    Some((*id, name.clone(), statement.pos))
                }
                _ => None,
            };
            body.push(statement);
            if let Some((id, name, pos)) = given {
                let program_name = self.own_name(&name);
                if let Some(global) = self.globals.get_mut(&program_name) {
                    global.ready = true;
                }
                body.push(Stmt {
                    pos,
                    kind: StmtKind::AssignGlobal {
                        name: program_name.clone(),
                        op: AssignOp::Set,
                        value: Expr {
                            pos,
                            kind: ExprKind::Variable { id, name },
                        },
                    },
                });
                globals.push(Global {
                    name: program_name,
                    ty: Annotation::FromValue { constant: true },
                });
            }
        }
        Ok(())
    }

    /// `name: T = value` of a `const` or `let`.
    fn declared_value(&mut self, declarator: &js::VariableDeclarator) -> Lowered<Given> {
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
                self.written_type(&name, ty)
            }
            None => self
                .null_start(declarator)
                .inspect(|found| {
                    if let Annotation::Written(ty) = found {
                        self.global_types.insert(name.clone(), ty.clone());
                    }
                })
                .unwrap_or(Annotation::FromValue {
                    constant: self.globals[&name].constant,
                }),
        };
        let Some(init) = &declarator.init else {
            let message = format!("variable `{written}` needs an initial value");
            return Err(self.error(id.span, message));
        };
        let value = self.expression(init)?;
        Ok(Given {
            name,
            ty,
            value,
            start: declarator.span.start,
        })
    }

    /// `static { ... }`, as a block among the statements of the initializer.
    fn static_block(&mut self, class: &js::Class, block: &js::StaticBlock) -> Lowered<Stmt> {
        let written = class.id.as_ref().expect("checked when registered").name;
        self.current_class = Some(self.own_name(written.as_str()));
        self.in_static = true;
        self.scopes.push(HashMap::new());
        let body = self.statements(&block.body);
        self.scopes.pop();
        self.in_static = false;
        self.current_class = None;
        Ok(Stmt {
            pos: self.position(block.span),
            kind: StmtKind::Block(body?),
        })
    }

    fn static_first_value(
        &mut self,
        class: &js::Class,
        field: &js::PropertyDefinition,
    ) -> Lowered<Given> {
        let written = class.id.as_ref().expect("checked when registered").name;
        let class_name = self.own_name(written.as_str());
        let PropertyKey::StaticIdentifier(key) = &field.key else {
            unreachable!("`declare_statics` has rejected anything else");
        };
        let member = (class_name.clone(), key.name.to_string());
        let name = self.statics[&member].program_name.clone();
        let ty = match &field.type_annotation {
            Some(annotation) if field.optional => {
                let ty = self.optional_type(&annotation.type_annotation)?;
                self.written_type(&name, ty)
            }
            Some(annotation) => {
                let ty = self.value_type(&annotation.type_annotation)?;
                self.written_type(&name, ty)
            }
            None => Annotation::FromValue {
                constant: self.globals[&name].constant,
            },
        };
        let value = match &field.value {
            Some(value) => {
                // What is `private` can be used here.
                self.current_class = Some(class_name);
                self.in_static = true;
                let value = self.expression(value);
                self.in_static = false;
                self.current_class = None;
                value?
            }
            None if field.optional => Expr {
                pos: self.position(field.key.span()),
                kind: ExprKind::Undefined,
            },
            None => {
                let message = format!("field `{name}` needs an initial value");
                return Err(self.error(field.key.span(), message));
            }
        };
        Ok(Given {
            name,
            ty,
            value,
            start: field.span.start,
        })
    }

    fn written_type(&mut self, name: &str, ty: Type) -> Annotation {
        self.global_types.insert(name.to_string(), ty.clone());
        Annotation::Written(ty)
    }

    /// The function that gives the variables their first values, with nothing in
    /// it yet.
    pub(crate) fn empty_initializer(&self, pos: Pos) -> Function {
        Function {
            name: INITIALIZER.to_string(),
            type_params: Vec::new(),
            bounds: Vec::new(),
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
}
