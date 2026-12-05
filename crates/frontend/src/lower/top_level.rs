//! What a file declares: its functions and types, found before any of them is
//! lowered, so that code can use one declared later.

use crate::lower::{Lowered, Lowerer, RESERVED_EXPORTS, const_functions, static_steps};
use crate::types::TypeSource;
use oxc_ast::ast::{self as js, Statement};
use oxc_span::{GetSpan, Span};

/// How a function at the top level is written.
pub(crate) enum Written<'a, 'b> {
    /// `function name() {}`
    Function(&'b js::Function<'a>),
    /// `export const name = () => ...`, with the place of the name.
    Const(&'b js::ArrowFunctionExpression<'a>, Span),
    /// `static name() {}` of the class of this name in the program.
    Static(&'b js::MethodDefinition<'a>, String),
}

/// What gives variables of the top level their first values.
#[derive(Clone, Copy)]
pub(crate) enum Initial<'a, 'b> {
    /// `const` or `let`
    Variables(&'b js::VariableDeclaration<'a>),
    /// The `static` fields of a class.
    Statics(&'b js::Class<'a>),
    /// A statement written among the declarations: `console.log(x);`, an `if`,
    /// a loop. It runs in its place when the program loads.
    Run(&'b Statement<'a>),
}

/// Can this statement stand at the top level, where it runs when the program loads?
fn runs_at_load(statement: &Statement) -> bool {
    matches!(
        statement,
        Statement::ExpressionStatement(_)
            | Statement::IfStatement(_)
            | Statement::ForStatement(_)
            | Statement::ForInStatement(_)
            | Statement::ForOfStatement(_)
            | Statement::WhileStatement(_)
            | Statement::DoWhileStatement(_)
            | Statement::SwitchStatement(_)
            | Statement::TryStatement(_)
            | Statement::ThrowStatement(_)
            | Statement::BlockStatement(_)
            | Statement::LabeledStatement(_)
            | Statement::EmptyStatement(_)
    )
}

/// A function at the top level.
pub(crate) struct Declared<'a, 'b> {
    pub(crate) written: Written<'a, 'b>,
    pub(crate) name: String,
    /// JavaScript can call it.
    pub(crate) exported: bool,
}

/// The top level of a file.
// `<'a, 'b>` are lifetimes: this only borrows nodes from the parsed tree.
pub(crate) struct TopLevel<'a, 'b> {
    pub(crate) functions: Vec<Declared<'a, 'b>>,
    pub(crate) types: Vec<TypeSource<'a, 'b>>,
    /// In the order written, which is the order they run in.
    pub(crate) globals: Vec<Initial<'a, 'b>>,
}

impl<'a, 'b> TopLevel<'a, 'b> {
    pub(crate) fn class(&mut self, node: &'b js::Class<'a>) {
        self.types.push(TypeSource::Class(node));
        // Their values are given where the class is written.
        if static_steps(node).next().is_some() {
            self.globals.push(Initial::Statics(node));
        }
    }
}

impl Lowerer {
    pub(crate) fn top_level<'a, 'b>(
        &mut self,
        statements: &'b [Statement<'a>],
    ) -> Lowered<TopLevel<'a, 'b>> {
        let mut found = TopLevel {
            functions: Vec::new(),
            types: Vec::new(),
            globals: Vec::new(),
        };
        self.find_null_starts(statements);
        let listed = self.export_lists(statements)?;
        for statement in statements {
            if let Some(declaration) = self.listed_declaration(statement, &listed)? {
                self.exported(declaration, &mut found)?;
                continue;
            }
            match statement {
                Statement::FunctionDeclaration(function) => {
                    self.declare_function(function, false, &mut found)?;
                }
                // Followed once every file's names are known.
                Statement::ImportDeclaration(_) => {}
                Statement::VariableDeclaration(node) => {
                    // A generic arrow function cannot be a closure held in a
                    // variable (a closure has one type), so it is a function.
                    let generic = const_functions(node).filter(|functions| {
                        functions
                            .iter()
                            .any(|(_, arrow)| arrow.type_parameters.is_some())
                    });
                    match generic {
                        Some(functions) => {
                            self.declare_consts(node, functions, false, &mut found)?
                        }
                        None => found.globals.push(Initial::Variables(node)),
                    }
                }
                Statement::TSInterfaceDeclaration(node) => {
                    found.types.push(TypeSource::Interface(node));
                }
                Statement::TSTypeAliasDeclaration(node) => {
                    found.types.push(TypeSource::Alias(node));
                }
                Statement::TSEnumDeclaration(node) => self.declare_enum(node)?,
                Statement::ClassDeclaration(node) => found.class(node),
                Statement::ExportDeclaration(export) => {
                    self.check_not_listed(&export.declaration, &listed)?;
                    self.exported(&export.declaration, &mut found)?;
                }
                Statement::ExportDefaultDeclaration(node) => {
                    self.default_export(node, &mut found)?;
                }
                // Read before the declarations.
                Statement::ExportNamedDeclaration(_) => {}
                Statement::ExportFromDeclaration(_) | Statement::ExportAllDeclaration(_) => {
                    return Err(self
                        .error(
                            statement.span(),
                            "export lists and re-exports are not supported",
                        )
                        .with_help("write `export` before the declaration itself"));
                }
                other if runs_at_load(other) => found.globals.push(Initial::Run(other)),
                other => {
                    return Err(self.error(
                        other.span(),
                        "only imports, declarations and plain statements (calls, `if`, loops, \
                         `try`) are allowed at the top level",
                    ));
                }
            }
        }
        self.finish_export_lists(statements, &listed)?;
        // After the functions, so that a clash is reported at the variable.
        for initial in &found.globals {
            if let Initial::Variables(declaration) = initial {
                self.declare_globals(declaration)?;
            }
        }
        Ok(found)
    }

    /// `function name() {}`, perhaps after `export`.
    pub(crate) fn declare_function<'a, 'b>(
        &mut self,
        function: &'b js::Function<'a>,
        exported: bool,
        found: &mut TopLevel<'a, 'b>,
    ) -> Lowered<()> {
        let Some(id) = &function.id else {
            return Err(self.error(function.span, "functions must have a name"));
        };
        let name = self.declare_named(id, Written::Function(function), exported, found)?;
        if function.type_parameters.is_some() {
            self.generic_functions.insert(name.clone());
        }
        if let Some(annotation) = &function.return_type
            && matches!(
                annotation.type_annotation,
                oxc_ast::ast::TSType::TSTypePredicate(_)
            )
        {
            self.guard_functions.insert(name);
        }
        Ok(())
    }

    /// Checks a function's name and records it. Returns its name in the
    /// program.
    pub(crate) fn declare_named<'a, 'b>(
        &mut self,
        id: &js::BindingIdentifier,
        written: Written<'a, 'b>,
        exported: bool,
        found: &mut TopLevel<'a, 'b>,
    ) -> Lowered<String> {
        let name = id.name.as_str();
        self.check_name(name, id.span)?;
        // Only the file being built has exports that JavaScript calls.
        let to_javascript = exported && self.in_entry();
        // The loader's own names for listeners start with `wasm_bindgen_`.
        let used_by_loader = RESERVED_EXPORTS.contains(&name) || name.starts_with("wasm_bindgen_");
        if to_javascript && used_by_loader {
            return Err(self.error(
                id.span,
                format!("`{name}` is a reserved name and cannot be exported"),
            ));
        }
        let program_name = self.claim(name);
        if !self.function_names.insert(program_name.clone()) {
            return Err(self.error(id.span, format!("function `{name}` is declared twice")));
        }
        let file = self.file_mut();
        file.values.insert(name.to_string(), program_name.clone());
        if exported {
            file.exported_values.insert(name.to_string());
        }
        found.functions.push(Declared {
            written,
            name: program_name.clone(),
            exported: to_javascript,
        });
        Ok(program_name)
    }
}
