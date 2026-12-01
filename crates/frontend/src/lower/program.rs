//! Lowers the files of a program into one.

use crate::ast::{Files, Function, Global, Program, TypeDecl};
use crate::diagnostic::LineIndex;
use crate::lower::{FunctionKind, Lowered, Lowerer, TopLevel};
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

    // First pass: collect the names that each file declares.
    let mut found = Vec::new();
    for (at, (program, _, _)) in trees.iter().enumerate() {
        lowerer.current = at;
        found.push(lowerer.declarations(program)?);
    }
    // Only now can each file take names from the others.
    for (at, (program, targets, _)) in trees.iter().enumerate() {
        lowerer.current = at;
        lowerer.imports(program, targets)?;
    }
    let aliases: Vec<(usize, &TypeSource)> = found
        .iter()
        .enumerate()
        .flat_map(|(at, file)| file.types.iter().map(move |source| (at, source)))
        .collect();
    lowerer.resolve_aliases(&aliases)?;

    // Second pass: lower the members, initial values and bodies. The variables
    // come first, since functions find all of them ready.
    let runs: Vec<bool> = trees.iter().map(|&(_, _, runs)| runs).collect();
    let (globals, initializer, unrun) = lowerer.variables(&found, &runs)?;
    let (types, mut functions) = lowerer.declared(found)?;
    functions.append(&mut lowerer.default_functions);

    Ok(Program {
        files,
        types,
        union_names: std::mem::take(&mut lowerer.union_names),
        functions,
        globals,
        initializer,
        unrun,
        aliased: std::mem::take(&mut lowerer.aliased),
        uses_dom: lowerer.uses_dom.get(),
    })
}

impl Lowerer {
    /// The functions, types and variables of one file, with their names
    /// recorded.
    fn declarations<'a, 'b>(&mut self, program: &'b js::Program<'a>) -> Lowered<TopLevel<'a, 'b>> {
        if let Some(directive) = program.directives.first() {
            return Err(self.error(directive.span, "directives are not supported"));
        }
        let found = self.top_level(&program.body)?;
        for source in &found.types {
            self.register_type(source)?;
        }
        Ok(found)
    }

    /// The variables of all the files; the function that gives them their first
    /// values, in the order the files run; and the same for files that do not
    /// run.
    fn variables(
        &mut self,
        found: &[TopLevel],
        runs: &[bool],
    ) -> Lowered<(Vec<Global>, Option<Function>, Option<Function>)> {
        let of = |wanted: bool| -> Vec<(usize, &js::VariableDeclaration)> {
            found
                .iter()
                .enumerate()
                .filter(|&(at, _)| runs[at] == wanted)
                .flat_map(|(at, file)| file.globals.iter().map(move |&node| (at, node)))
                .collect()
        };
        let (mut globals, mut initializer) = self.lower_globals(&of(true))?;
        let (more, unrun) = self.lower_globals(&of(false))?;
        globals.extend(more);
        // Variables need the function that fills them, even if it fills none.
        if initializer.is_none() {
            initializer = unrun
                .as_ref()
                .map(|unrun| self.empty_initializer(unrun.pos));
        }
        Ok((globals, initializer, unrun))
    }

    /// The types and functions of all the files.
    fn declared(&mut self, found: Vec<TopLevel>) -> Lowered<(Vec<TypeDecl>, Vec<Function>)> {
        let mut types = Vec::new();
        let mut functions = Vec::new();
        for (at, file) in found.into_iter().enumerate() {
            self.current = at;
            for source in &file.types {
                types.extend(self.type_declaration(source)?);
            }
            for declared in file.functions {
                functions.push(self.function(
                    declared.function,
                    declared.name,
                    declared.exported,
                    FunctionKind::Plain,
                )?);
            }
        }
        Ok((types, functions))
    }
}
