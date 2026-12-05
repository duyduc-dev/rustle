//! Lowers the files of a program into one.

use crate::ast::{Files, Function, Generics, Global, Program, TypeDecl};
use crate::diagnostic::Diagnostic;
use crate::diagnostic::LineIndex;
use crate::lower::inherit::inherit;
use crate::lower::{FunctionKind, Initial, Initials, Lowered, Lowerer, TopLevel, Written};
use crate::scope::FileScope;
use crate::types::TypeSource;
use oxc_ast::ast as js;

/// One parsed file.
pub(crate) struct Script<'a> {
    pub(crate) program: js::Program<'a>,
    /// What turns places in it into lines.
    pub(crate) positions: LineIndex,
    /// The file each of its `import` declarations names, in the order written.
    pub(crate) targets: Vec<usize>,
    /// Whether the program runs it. A file imported only for types does not run.
    pub(crate) runs: bool,
}

/// `scripts` are in the order of `files`: those that run come first, in the order
/// they run. `entry` is the one being built.
pub(crate) fn lower(files: Files, entry: usize, scripts: Vec<Script>) -> Lowered<Program> {
    let mut scopes = Vec::new();
    // Taken apart, so that the names can be moved out while the trees stay.
    let mut trees = Vec::new();
    for (script, file) in scripts.into_iter().zip(files.all()) {
        scopes.push(FileScope::new(script.positions, file.name.clone()));
        trees.push((script.program, script.targets, script.runs));
    }
    let mut lowerer = Lowerer::new(scopes, entry);
    let mut program = lowerer.join(files, &trees).map_err(|mut error| {
        lowerer.renamed.restore(&mut error);
        error
    })?;
    program.renamed = lowerer.renamed;
    Ok(program)
}

/// What is learned from the variables of all the files.
struct Variables {
    globals: Vec<Global>,
    /// The function that gives them their first values.
    initializer: Option<Function>,
    /// The same for files that do not run.
    unrun: Option<Function>,
    initials: Initials,
}

/// One file's syntax tree, the files it imports, and whether it runs.
type Tree<'a> = (js::Program<'a>, Vec<usize>, bool);

impl Lowerer {
    fn join(&mut self, files: Files, trees: &[Tree]) -> Lowered<Program> {
        // First pass: collect the names that each file declares.
        let found = self.all_declarations(trees)?;
        // Only now can each file take names from the others.
        for (at, (program, targets, _)) in trees.iter().enumerate() {
            self.current = at;
            self.imports(program, targets)?;
        }
        let aliases: Vec<(usize, &TypeSource)> = found
            .iter()
            .enumerate()
            .flat_map(|(at, file)| file.types.iter().map(move |source| (at, source)))
            .collect();
        self.resolve_aliases(&aliases)?;
        for (at, (program, _, _)) in trees.iter().enumerate() {
            self.current = at;
            self.define_inlines(program)?;
        }

        // Second pass: lower the members, initial values and bodies. The
        // variables come first, since functions find all of them ready.
        let runs: Vec<bool> = trees.iter().map(|&(_, _, runs)| runs).collect();
        let mut variables = self.variables(&found, &runs)?;
        let (types, mut functions) = self.declared(found)?;
        let mut types = types;
        inherit(&mut types, &self.parent_args, &files.entry().path)?;
        self.resolve_derived(&mut types)?;
        let types = with_implementors(types);
        let (generic_types, types): (Vec<TypeDecl>, Vec<TypeDecl>) = types
            .into_iter()
            .partition(|declaration| !declaration.type_params.is_empty());
        functions.append(&mut self.default_functions);
        let (generics, mut functions): (Vec<Function>, Vec<Function>) = functions
            .drain(..)
            .partition(|function| !function.type_params.is_empty());
        self.guard_early_calls(
            &variables.initials,
            &mut variables.initializer,
            &mut variables.globals,
            &mut functions,
        );

        let mut program = Program {
            files,
            types,
            generic_types: Generics::new(generic_types),
            union_names: std::mem::take(&mut self.union_names),
            enums: std::mem::take(&mut self.enums),
            functions,
            generics,
            globals: variables.globals,
            initializer: variables.initializer,
            unrun: variables.unrun,
            aliased: std::mem::take(&mut self.aliased),
            // Filled in by the caller, which needs it for errors too.
            renamed: Default::default(),
            uses_dom: self.uses_dom.get(),
        };
        // `Box<number>` becomes a class of its own.
        let mut generics = std::mem::take(&mut program.generic_types);
        generics.program(&mut program);
        if let Some((name, pos)) = &generics.overflowed {
            let message = format!("`{name}` asks for more and more copies of itself");
            return Err(Diagnostic::new(&program.files.entry().path, *pos, message));
        }
        if let Some((written, pos)) = &generics.bad_key {
            let message = format!(
                "`{written}` cannot be made: a key of a `Map` or a member of a `Set` must be a \
                 string, a number, a boolean or an object"
            );
            return Err(Diagnostic::new(&program.files.entry().path, *pos, message));
        }
        for (made, written) in generics.written() {
            self.renamed
                .add_member(made.clone(), written.clone(), String::new());
        }
        program.generic_types = generics;
        Ok(program)
    }

    /// What each file declares. The file being built goes first, so that its
    /// names stay as written: JavaScript calls its exports by them.
    fn all_declarations<'a, 'b>(
        &mut self,
        trees: &'b [Tree<'a>],
    ) -> Lowered<Vec<TopLevel<'a, 'b>>> {
        let mut order: Vec<usize> = (0..trees.len()).collect();
        // `false` sorts before `true`, and the rest keep their order.
        order.sort_by_key(|&at| at != self.entry);
        let mut found = Vec::new();
        for at in order {
            self.current = at;
            found.push((at, self.declarations(&trees[at].0)?));
        }
        found.sort_by_key(|&(at, _)| at);
        Ok(found.into_iter().map(|(_, file)| file).collect())
    }

    /// The functions, types and variables of one file, with their names
    /// recorded.
    fn declarations<'a, 'b>(&mut self, program: &'b js::Program<'a>) -> Lowered<TopLevel<'a, 'b>> {
        if let Some(directive) = program.directives.first() {
            return Err(self.error(directive.span, "directives are not supported"));
        }
        self.name_inlines(program)?;
        let mut found = self.top_level(&program.body)?;
        for source in &found.types {
            self.register_type(source)?;
        }
        // A class has its name in the program only now.
        let classes: Vec<&js::Class> = found.types.iter().filter_map(TypeSource::class).collect();
        for &class in &classes {
            self.declare_statics(class, &mut found)?;
        }
        self.register_heritage(&classes)?;
        Ok(found)
    }

    /// The variables of all the files, which get their values in the order the
    /// files run.
    fn variables(&mut self, found: &[TopLevel], runs: &[bool]) -> Lowered<Variables> {
        let of = |wanted: bool| -> Vec<(usize, Initial)> {
            found
                .iter()
                .enumerate()
                .filter(|&(at, _)| runs[at] == wanted)
                .flat_map(|(at, file)| file.globals.iter().map(move |&initial| (at, initial)))
                .collect()
        };
        let (mut globals, mut initializer, initials) = self.lower_globals(&of(true))?;
        // Those of files that do not run reach nothing.
        let (more, unrun, _) = self.lower_globals(&of(false))?;
        globals.extend(more);
        // Variables need the function that fills them, even if it fills none.
        if initializer.is_none() {
            initializer = unrun
                .as_ref()
                .map(|unrun| self.empty_initializer(unrun.pos));
        }
        Ok(Variables {
            globals,
            initializer,
            unrun,
            initials,
        })
    }

    /// The types and functions of all the files.
    fn declared(&mut self, found: Vec<TopLevel>) -> Lowered<(Vec<TypeDecl>, Vec<Function>)> {
        let mut types = std::mem::take(&mut self.inline_types);
        let mut functions = Vec::new();
        for (at, file) in found.into_iter().enumerate() {
            self.current = at;
            for source in &file.types {
                let declared = self.type_declaration(source)?;
                types.extend(declared.filter(|d| !self.hidden_classes.contains(&d.name)));
                types.append(&mut self.extra_types);
            }
            for declared in file.functions {
                let (name, exported) = (declared.name, declared.exported);
                functions.push(match declared.written {
                    Written::Function(node) => {
                        self.function(node, name, exported, FunctionKind::Plain)?
                    }
                    Written::Const(node, at) => self.const_function(node, name, exported, at)?,
                    Written::Static(node, class) => self.static_method(node, name, class)?,
                });
            }
        }
        functions.extend(self.value_getters());
        Ok((types, functions))
    }
}

/// Each interface learns which classes implement it.
fn with_implementors(mut types: Vec<TypeDecl>) -> Vec<TypeDecl> {
    let pairs: Vec<(String, String)> = types
        .iter()
        .flat_map(|class| {
            class
                .implements
                .iter()
                .map(|interface| (interface.clone(), class.name.clone()))
        })
        .collect();
    for (interface, class) in pairs {
        if let Some(found) = types
            .iter_mut()
            .find(|declaration| declaration.name == interface)
        {
            found.implementors.push(class);
        }
    }
    types
}
