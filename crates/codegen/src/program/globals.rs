//! The variables declared at the top of the file.

use crate::generator::Generator;
use crate::names::global_name;
use tsrs_checker::typed::Program;

impl Generator {
    /// A `static` for each, empty until the initializer fills it.
    pub(crate) fn globals(&mut self, program: &Program) {
        if program.globals.is_empty() {
            return;
        }
        self.uses_globals = true;
        self.line("");
        // `thread_local!` declares global variables, one set per thread. A Wasm
        // program has one thread.
        self.line("thread_local! {");
        self.depth += 1;
        for (name, ty) in &program.globals {
            let ty = self.type_text(ty);
            let name = global_name(name);
            self.line(&format!(
                "static {name}: Global<{ty}> = const {{ Global::new() }};"
            ));
        }
        self.depth -= 1;
        self.line("}");
    }
}
