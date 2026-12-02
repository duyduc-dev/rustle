//! A function: its signature, parameters and body.

use crate::generator::Generator;
use crate::names::rust_name;
use crate::needs::Need;
use tsrs_checker::typed::{Function, Param, Type};

impl Generator {
    pub(crate) fn function(&mut self, function: &Function) {
        self.loop_count = 0;
        self.last_comment_line = 0;
        self.source_comment(function.line);
        self.mark(function.line);

        // JavaScript calls a wrapper, which calls the function itself.
        if function.exported {
            self.entry_wrapper(function);
            self.line("");
            self.last_comment_line = 0;
            self.source_comment(function.line);
            self.mark(function.line);
        }

        let name = rust_name(&function.name);
        let params = self.parameters(function);
        let mut returns = self.type_text(&function.return_type);
        let mut return_type = function.return_type.clone();
        let throws = self.throwers.contains(&function.name);
        if throws {
            // The value, or the error that was thrown. `Type::Error` only stands
            // for "something is returned".
            let value = if return_type == Type::Void {
                "()"
            } else {
                &returns
            };
            returns = format!("Result<{value}, Error>");
            return_type = Type::Error;
            self.need(Need::Error);
        }
        self.signature(false, &name, &params, &return_type, &returns);
        self.result_function = throws;
        self.stack_check(&function.name);
        self.share_parameters(&function.params);
        self.block(&function.body);
        self.result_function = false;
        if throws && function.return_type == Type::Void {
            self.depth += 1;
            self.line("Ok(())");
            self.depth -= 1;
        }
        self.line("}");
    }

    /// The first line of a function that needs a stack check. `key` names the
    /// function as the recursion analysis does.
    pub(crate) fn stack_check(&mut self, key: &str) {
        if self.recursive.contains(key) {
            self.depth += 1;
            self.line("__stack_check();");
            self.depth -= 1;
        }
    }

    /// Parameters that closures share and something assigns move into cells.
    pub(crate) fn share_parameters(&mut self, params: &[Param]) {
        for param in params.iter().filter(|param| param.shared) {
            let name = rust_name(&param.name);
            let (ty, cell) = self.cell(&param.ty);
            self.depth += 1;
            self.line(&format!("let {name}: {ty} = Rc::new({cell}::new({name}));"));
            self.depth -= 1;
        }
    }

    pub(crate) fn parameters(&mut self, function: &Function) -> Vec<String> {
        function
            .params
            .iter()
            .map(|param| {
                let mutable = if param.mutable { "mut " } else { "" };
                format!(
                    "{mutable}{}: {}",
                    rust_name(&param.name),
                    self.type_text(&param.ty)
                )
            })
            .collect()
    }

    pub(crate) fn signature(
        &mut self,
        public: bool,
        name: &str,
        params: &[String],
        return_type: &Type,
        returns: &str,
    ) {
        let visibility = if public { "pub " } else { "" };
        let returns = match return_type {
            Type::Void => String::new(),
            _ => format!(" -> {returns}"),
        };
        self.line(&format!(
            "{visibility}fn {name}({}){returns} {{",
            params.join(", ")
        ));
    }
}
