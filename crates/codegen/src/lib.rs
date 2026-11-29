//! Turns the checked tree into Rust source text, using plain string building.

mod names;
mod objects;
mod recursion;
mod stops;

use std::collections::HashSet;
use std::path::Path;

use tsrs_checker::typed::{
    AssignOp, BinaryOp, Expr, ExprKind, Function, Program, Stmt, StmtKind, Type, UnaryOp,
};

pub use names::rust_name;
pub use stops::stops_module;

/// `toI32(x)` in the generated code.
const TO_I32: &str = "
/// `toI32(x)`: drops the fraction. Stops if the result does not fit in an `i32`.
#[track_caller]
fn __to_i32(value: f64) -> i32 {
    let whole = value.trunc();
    // `NaN` fails both comparisons.
    if whole >= -2147483648.0 && whole <= 2147483647.0 {
        whole as i32
    } else {
        panic!(\"toI32: {value} does not fit in an i32\");
    }
}
";

/// Guards `i32` parameters of exported functions.
const EXACT_I32: &str = "
/// Checks a number arriving from JavaScript: it must already be an exact `i32`.
#[track_caller]
fn __exact_i32(value: f64) -> i32 {
    if value.fract() == 0.0 && value >= -2147483648.0 && value <= 2147483647.0 {
        value as i32
    } else {
        panic!(\"expected an i32, got {value}\");
    }
}
";

/// Division that gives `NaN` for zero by zero, as it must.
const DIV: &str = "
/// `a / b` where `a` may be zero.
///
/// Works around a compiler bug (LLVM 23, issue 246503) that turns `c * (0.0 / b)`
/// into zero even when `b` is zero and the answer is `NaN`. `black_box` hides `a`
/// from the optimizer, which prevents that rewrite.
#[inline(always)]
fn __div(a: f64, b: f64) -> f64 {
    std::hint::black_box(a) / b
}
";

/// `%` on two `number` values.
const REM: &str = "
/// `a % b`.
///
/// Wasm has no instruction for the remainder of two floats, so Rust's `%` calls a
/// slow library routine. For whole numbers, the usual case, the integer
/// instruction gives the same answer many times faster.
#[inline(always)]
fn __rem(a: f64, b: f64) -> f64 {
    let (x, y) = (a as i64, b as i64);
    // Only whole numbers survive the round trip. `i64::MAX` is excluded because
    // floats too large to fit become it, and it converts back to 2^63.
    if x as f64 == a && y as f64 == b && x != i64::MAX && y != i64::MAX {
        // `None` for `% 0`, and for the one case whose quotient overflows.
        if let Some(remainder) = x.checked_rem(y) {
            // The sign follows `a`, also for zero: `-4 % 2` is `-0`.
            return (remainder as f64).copysign(a);
        }
    }
    a % b
}
";

/// Guards recursive functions.
const STACK_CHECK: &str = "
/// Stops a runaway recursion while there is still room to report it.
///
/// Rust keeps some local values on a stack inside the Wasm memory, which grows
/// downwards. The address of a local shows how far down it has come. Overflowing
/// it would leave the module unusable.
#[inline(always)]
#[track_caller]
fn __stack_check() {
    let here = 0u8;
    if (std::hint::black_box(&here) as *const u8 as usize) < 64 * 1024 {
        panic!(\"recursion is too deep\");
    }
}
";

/// `===` between objects that may be null.
const SAME: &str = "
/// `a === b`: both null, or the very same object.
fn __same<T>(a: &Option<Rc<T>>, b: &Option<Rc<T>>) -> bool {
    a.as_ref().map(Rc::as_ptr) == b.as_ref().map(Rc::as_ptr)
}
";

/// Moves strings between JavaScript and `Str`.
const STR_FROM_JS: &str = "
/// Copies a JavaScript string into a `Str`.
#[track_caller]
fn __str_from_js(value: js_sys::JsString) -> Str {
    if !value.is_string() {
        panic!(\"expected a string\");
    }
    // The quick conversion turns unpaired surrogates into U+FFFD. Only if that
    // character shows up is the exact, slower copy needed.
    let text = String::from(&value);
    if text.contains('\\u{FFFD}') {
        Str::from_units(value.iter().collect())
    } else {
        Str::new(&text)
    }
}
";

const STR_TO_JS: &str = "
/// Copies a `Str` into a JavaScript string.
fn __str_to_js(value: &Str) -> js_sys::JsString {
    match String::from_utf16(value.units()) {
        Ok(text) => js_sys::JsString::from(text.as_str()),
        // Unpaired surrogates: pass the code units, a limited number per call.
        Err(_) => value
            .units()
            .chunks(4096)
            .fold(js_sys::JsString::from(\"\"), |joined, chunk| {
                joined.concat(&js_sys::JsString::from_char_code(chunk))
            }),
    }
}
";

/// The content of one generated `.rs` file.
pub struct Generated {
    pub rust: String,
    /// The file uses the runtime library, as `mod __rt`.
    pub needs_runtime: bool,
    /// Set when the file has exports and therefore uses `mod __stops`. Pairs of
    /// (line in `rust`, line in the source), for `stops_module`.
    pub stop_lines: Option<Vec<(u32, u32)>>,
}

pub fn generate(program: &Program) -> Generated {
    // Comments name the file without its folders.
    let file_name = Path::new(&program.file_name)
        .file_name()
        .map_or(program.file_name.clone(), |name| {
            name.to_string_lossy().into_owned()
        });
    let mut generator = Generator {
        out: String::new(),
        depth: 0,
        last_comment_line: 0,
        loops: Vec::new(),
        loop_count: 0,
        uses_to_i32: false,
        uses_exact_i32: false,
        uses_str: false,
        uses_str_from_js: false,
        uses_str_to_js: false,
        uses_div: false,
        uses_rem: false,
        uses_array: false,
        uses_cell: false,
        uses_field: false,
        uses_rc: false,
        uses_same: false,
        recursive: recursion::functions_to_check(program),
        cyclic_types: recursion::types_in_cycles(program),
        in_constructor: false,
        lines_written: 0,
        source_lines: Vec::new(),
        file_name,
    };

    generator.line(&format!(
        "// Generated by tsrs from {}. Do not edit.",
        generator.file_name
    ));
    // Source names are kept as written (`sumTo`, not `sum_to`), and unused or
    // unreachable code in your source should not warn about generated code.
    generator.line("#![allow(non_snake_case, dead_code, unused_variables, unused_assignments)]");
    generator.line("#![allow(unreachable_code, unused_comparisons)]");
    // rustc rejects mistakes it can foresee, such as `x % 0`. They must instead
    // stop at run time, like any other `i32` error.
    generator.line("#![allow(arithmetic_overflow, unconditional_panic)]");
    let header_end = generator.out.len();
    let has_exports = program.functions.iter().any(|function| function.exported);
    if has_exports {
        generator.line("");
        generator.line("use wasm_bindgen::prelude::*;");
    }
    for declaration in &program.types {
        generator.line("");
        generator.type_declaration(declaration);
    }
    for function in &program.functions {
        generator.line("");
        generator.function(function);
    }
    if generator.uses_to_i32 {
        generator.out.push_str(TO_I32);
    }
    if generator.uses_exact_i32 {
        generator.out.push_str(EXACT_I32);
    }
    if generator.uses_div {
        generator.out.push_str(DIV);
    }
    if generator.uses_rem {
        generator.out.push_str(REM);
    }
    if !generator.recursive.is_empty() {
        generator.out.push_str(STACK_CHECK);
    }
    if generator.uses_same {
        generator.out.push_str(SAME);
    }
    if generator.uses_str_from_js {
        generator.out.push_str(STR_FROM_JS);
    }
    if generator.uses_str_to_js {
        generator.out.push_str(STR_TO_JS);
    }
    // Only now is it known which runtime types the file mentions.
    let mut header = String::new();
    let mut imports = String::new();
    if generator.uses_cell {
        imports.push_str("use std::cell::Cell;\n");
    }
    if generator.uses_rc {
        imports.push_str("use std::rc::Rc;\n");
    }
    if !imports.is_empty() {
        header.push('\n');
        header.push_str(&imports);
    }
    let runtime_types: Vec<&str> = [
        (generator.uses_array, "Array"),
        (generator.uses_field, "Field"),
        (generator.uses_str, "Str"),
    ]
    .iter()
    .filter_map(|&(used, name)| used.then_some(name))
    .collect();
    if !runtime_types.is_empty() {
        header.push_str("\nmod __rt;\n");
        for name in &runtime_types {
            header.push_str(&format!("use __rt::{name};\n"));
        }
    }
    if has_exports {
        header.push_str("\nmod __stops;\n");
    }
    generator.out.insert_str(header_end, &header);
    // The inserted lines push everything recorded so far further down.
    let inserted = header.matches('\n').count() as u32;
    let stop_lines = has_exports.then(|| {
        generator
            .source_lines
            .iter()
            .map(|&(rust, source)| (rust + inserted, source))
            .collect()
    });
    Generated {
        rust: generator.out,
        needs_runtime: !runtime_types.is_empty(),
        stop_lines,
    }
}

/// How `break` and `continue` must be written inside one particular loop.
struct LoopLabels {
    on_break: Option<String>,
    /// Set when `continue` has to leave a labeled block instead.
    on_continue: Option<String>,
}

struct Generator {
    file_name: String,
    out: String,
    /// Current indentation level.
    depth: usize,
    last_comment_line: usize,
    /// Innermost loop last.
    loops: Vec<LoopLabels>,
    loop_count: usize,
    /// Which helper functions the file needs.
    uses_to_i32: bool,
    uses_exact_i32: bool,
    uses_str: bool,
    uses_str_from_js: bool,
    uses_str_to_js: bool,
    uses_div: bool,
    uses_rem: bool,
    uses_array: bool,
    uses_cell: bool,
    uses_field: bool,
    uses_rc: bool,
    uses_same: bool,
    /// Recursive functions that start with a stack check.
    recursive: HashSet<String>,
    /// Types whose objects can form chains.
    cyclic_types: recursion::CyclicTypes,
    /// Where `this` is called `this` and not `self`.
    in_constructor: bool,
    lines_written: u32,
    source_lines: Vec<(u32, u32)>,
}

impl Generator {
    fn line(&mut self, text: &str) {
        if !text.is_empty() {
            for _ in 0..self.depth {
                self.out.push_str("    ");
            }
            self.out.push_str(text);
        }
        self.out.push('\n');
        self.lines_written += 1;
    }

    /// Records that the Rust written from here on comes from this source line.
    fn mark(&mut self, source_line: usize) {
        self.source_lines
            .push((self.lines_written + 1, source_line as u32));
    }

    /// Writes `// from file.ts:12`, once per source line.
    fn source_comment(&mut self, line: usize) {
        if line != self.last_comment_line {
            self.line(&format!("// from {}:{line}", self.file_name));
            self.last_comment_line = line;
        }
    }

    fn function(&mut self, function: &Function) {
        self.loop_count = 0;
        self.last_comment_line = 0;
        self.source_comment(function.line);
        self.mark(function.line);

        // Values that need checking or converting on the way in or out go
        // through a wrapper: JS would silently turn 2.5 into 2 for an `i32`, and
        // `Str` is not a type it knows.
        let converted = function.return_type == Type::String
            || function
                .params
                .iter()
                .any(|param| matches!(&param.ty, Type::I32 | Type::String));
        let checked_entry = function.exported && converted;
        if checked_entry {
            self.entry_wrapper(function);
            self.line("");
            self.last_comment_line = 0;
            self.source_comment(function.line);
            self.mark(function.line);
        }

        let exported = function.exported && !checked_entry;
        let name = rust_name(&function.name);
        if exported {
            if name.starts_with("__") {
                // The Rust name had to change, so tell JS the original one.
                self.line(&format!("#[wasm_bindgen(js_name = \"{}\")]", function.name));
            } else {
                self.line("#[wasm_bindgen]");
            }
        }
        let params = self.parameters(function);
        let returns = self.type_text(&function.return_type);
        self.signature(exported, &name, &params, &function.return_type, &returns);
        self.stack_check(&function.name);
        self.block(&function.body);
        self.line("}");
    }

    /// The first line of a function that needs a stack check. `key` names the
    /// function as the recursion analysis does.
    fn stack_check(&mut self, key: &str) {
        if self.recursive.contains(key) {
            self.depth += 1;
            self.line("__stack_check();");
            self.depth -= 1;
        }
    }

    fn parameters(&mut self, function: &Function) -> Vec<String> {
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

    /// The function JavaScript calls when parameters need checking.
    fn entry_wrapper(&mut self, function: &Function) {
        self.line("// Called from JavaScript: checks and converts the values.");
        self.line(&format!("#[wasm_bindgen(js_name = \"{}\")]", function.name));
        let mut params = Vec::new();
        let mut args = Vec::new();
        for param in &function.params {
            let name = rust_name(&param.name);
            match &param.ty {
                Type::I32 => {
                    self.uses_exact_i32 = true;
                    params.push(format!("{name}: f64"));
                    args.push(format!("__exact_i32({name})"));
                }
                Type::String => {
                    self.uses_str_from_js = true;
                    params.push(format!("{name}: js_sys::JsString"));
                    args.push(format!("__str_from_js({name})"));
                }
                other => {
                    params.push(format!("{name}: {}", self.type_text(other)));
                    args.push(name);
                }
            }
        }
        let wrapper = format!("__export_{}", function.name);
        let returns = if function.return_type == Type::String {
            "js_sys::JsString".to_string()
        } else {
            self.type_text(&function.return_type)
        };
        self.signature(true, &wrapper, &params, &function.return_type, &returns);
        // A parameter may share the function's name and would hide it. `self::`
        // means "the item in this module".
        let hidden = function.params.iter().any(|p| p.name == function.name);
        let path = if hidden { "self::" } else { "" };
        let mut call = format!("{path}{}({})", rust_name(&function.name), args.join(", "));
        if function.return_type == Type::String {
            self.uses_str_to_js = true;
            call = format!("__str_to_js(&{call})");
        }
        self.depth += 1;
        self.line(&call);
        self.depth -= 1;
        self.line("}");
    }

    fn signature(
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

    /// Writes statements one level deeper than the current one.
    fn block(&mut self, statements: &[Stmt]) {
        self.depth += 1;
        for statement in statements {
            self.statement(statement);
        }
        self.depth -= 1;
    }

    fn statement(&mut self, statement: &Stmt) {
        self.source_comment(statement.line);
        self.mark(statement.line);
        match &statement.kind {
            StmtKind::Let {
                name,
                ty,
                mutable,
                value,
            } => {
                let mutable = if *mutable { "mut " } else { "" };
                let value = self.expression(value);
                let ty = self.type_text(ty);
                self.line(&format!(
                    "let {mutable}{}: {ty} = {value};",
                    rust_name(name)
                ));
            }
            StmtKind::Assign { name, op, value } => {
                if value.ty == Type::String
                    && let Some(added) = appended(name, *op, value)
                {
                    let added = self.joined(added);
                    self.line(&format!("{}.append({added});", rust_name(name)));
                    return;
                }
                if *op == AssignOp::Divide && !is_nonzero_literal(value) {
                    self.uses_div = true;
                    let name = rust_name(name);
                    let value = self.expression(value);
                    self.line(&format!("{name} = __div({name}, {value});"));
                    return;
                }
                if *op == AssignOp::Remainder && value.ty == Type::Number {
                    self.uses_rem = true;
                    let name = rust_name(name);
                    let value = self.expression(value);
                    self.line(&format!("{name} = __rem({name}, {value});"));
                    return;
                }
                let operator = match op {
                    AssignOp::Set => "=",
                    AssignOp::Add => "+=",
                    AssignOp::Subtract => "-=",
                    AssignOp::Multiply => "*=",
                    AssignOp::Divide => "/=",
                    AssignOp::Remainder => "%=",
                };
                let value = self.expression(value);
                self.line(&format!("{} {operator} {value};", rust_name(name)));
            }
            StmtKind::AssignElement {
                object,
                index,
                op,
                value,
            } => self.element_assignment(object, index, *op, value),
            StmtKind::AssignField {
                object,
                field,
                op,
                value,
            } => self.field_assignment(object, field, *op, value),
            StmtKind::Construct { class, fields } => {
                let object = self.object_value(class, fields);
                self.line(&format!("let this = {object};"));
            }
            StmtKind::ForOf {
                name,
                mutable,
                iterable,
                body,
            } => {
                let mutable = if *mutable { "mut " } else { "" };
                let iterable = self.borrowed(iterable);
                self.line(&format!(
                    "for {mutable}{} in {iterable}.iter() {{",
                    rust_name(name)
                ));
                // `break` and `continue` mean the same here as in the source.
                self.loops.push(LoopLabels {
                    on_break: None,
                    on_continue: None,
                });
                self.block(body);
                self.loops.pop();
                self.line("}");
            }
            StmtKind::Call(call) => {
                let call = match &call.kind {
                    // Popping an empty array is fine if the result is not used.
                    ExprKind::Pop(array) => format!("{}.remove_last()", self.borrowed(array)),
                    _ => self.expression(call),
                };
                self.line(&format!("{call};"));
            }
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => self.if_chain(condition, then_body, else_body.as_deref()),
            StmtKind::Loop {
                init,
                condition,
                update,
                body,
            } => self.loop_statement(
                statement.line,
                init,
                condition.as_ref(),
                update.as_deref(),
                body,
            ),
            StmtKind::Block(body) => {
                self.line("{");
                self.block(body);
                self.line("}");
            }
            StmtKind::Break => {
                let label = self.loops.last().and_then(|l| l.on_break.clone());
                match label {
                    Some(label) => self.line(&format!("break {label};")),
                    None => self.line("break;"),
                }
            }
            StmtKind::Continue => {
                let label = self.loops.last().and_then(|l| l.on_continue.clone());
                match label {
                    // Leaving the labeled block skips the rest of the body but
                    // still runs the `for` update that follows it.
                    Some(label) => self.line(&format!("break {label};")),
                    None => self.line("continue;"),
                }
            }
            StmtKind::Return(value) => match value {
                // The last line of a constructor hands over the new object.
                Some(Expr {
                    kind: ExprKind::This,
                    ..
                }) if self.in_constructor => self.line("return this;"),
                Some(value) => {
                    let value = self.expression(value);
                    self.line(&format!("return {value};"));
                }
                None => self.line("return;"),
            },
        }
    }

    fn element_assignment(&mut self, object: &Expr, index: &Expr, op: AssignOp, value: &Expr) {
        let Some(op) = binary_op(op) else {
            let object = self.borrowed(object);
            let index = self.expression(index);
            let value = self.expression(value);
            self.line(&format!("{object}.set({index}, {value});"));
            return;
        };
        // `a[i] += v` reads the element, then evaluates `v`, then writes. If any
        // part calls a function, name the parts so each is evaluated only once.
        if ![object, index, value].into_iter().any(has_effects) {
            let old = element_at(object.clone(), index.clone(), &value.ty);
            let new = combine(op, old, value.clone());
            let object = self.borrowed(object);
            let index = self.expression(index);
            let new = self.expression(&new);
            self.line(&format!("{object}.set({index}, {new});"));
            return;
        }
        let array = variable("__array", object.ty.clone());
        let position = variable("__index", index.ty.clone());
        let old = variable("__old", value.ty.clone());
        self.line("{");
        self.depth += 1;
        let object = self.expression(object);
        self.line(&format!("let __array = {object};"));
        let index = self.expression(index);
        self.line(&format!("let __index = {index};"));
        let read = element_at(array, position, &value.ty);
        let read = self.expression(&read);
        self.line(&format!("let __old = {read};"));
        let new = combine(op, old, value.clone());
        let new = self.expression(&new);
        self.line(&format!("__array.set(__index, {new});"));
        self.depth -= 1;
        self.line("}");
    }

    fn if_chain(&mut self, condition: &Expr, then_body: &[Stmt], else_body: Option<&[Stmt]>) {
        let condition = self.expression(condition);
        self.line(&format!("if {condition} {{"));
        self.block(then_body);
        let mut rest = else_body;
        while let Some(body) = rest {
            // An `else` holding only another `if` is written as `else if`.
            if let [
                Stmt {
                    line,
                    kind:
                        StmtKind::If {
                            condition,
                            then_body,
                            else_body,
                        },
                },
            ] = body
            {
                self.mark(*line);
                let condition = self.expression(condition);
                self.line(&format!("}} else if {condition} {{"));
                self.block(then_body);
                rest = else_body.as_deref();
            } else {
                self.line("} else {");
                self.block(body);
                rest = None;
            }
        }
        self.line("}");
    }

    /// Rust has no `for (init; condition; update)`, so it becomes:
    ///
    /// ```text
    /// {
    ///     init;
    ///     while condition {
    ///         body
    ///         update;
    ///     }
    /// }
    /// ```
    fn loop_statement(
        &mut self,
        line: usize,
        init: &[Stmt],
        condition: Option<&Expr>,
        update: Option<&Stmt>,
        body: &[Stmt],
    ) {
        // The outer braces keep the loop variable scoped to the loop.
        if !init.is_empty() {
            self.line("{");
            self.depth += 1;
            for statement in init {
                self.statement(statement);
            }
        }

        // A plain `continue` would skip the update written after the body.
        let labeled_body = update.is_some() && contains_jump(body, Jump::Continue);
        // Inside a labeled block, Rust requires `break` to name its target.
        let labeled_loop = labeled_body && contains_jump(body, Jump::Break);
        self.loop_count += 1;
        let loop_label = format!("'loop{}", self.loop_count);
        let body_label = format!("'body{}", self.loop_count);

        // A stop in the condition belongs to the line of the loop.
        self.mark(line);

        let header = match condition {
            // `loop` tells Rust the loop only ends through `break` or `return`.
            None
            | Some(Expr {
                kind: ExprKind::Boolean(true),
                ..
            }) => "loop".to_string(),
            Some(condition) => format!("while {}", self.expression(condition)),
        };
        if labeled_loop {
            self.line(&format!("{loop_label}: {header} {{"));
        } else {
            self.line(&format!("{header} {{"));
        }
        self.loops.push(LoopLabels {
            on_break: labeled_loop.then_some(loop_label),
            on_continue: labeled_body.then(|| body_label.clone()),
        });
        self.depth += 1;

        if labeled_body {
            self.line(&format!("{body_label}: {{"));
            self.block(body);
            self.line("}");
        } else if update.is_some_and(|update| body_shadows(body, update)) {
            // Without braces, the update would see the body's variable.
            self.line("{");
            self.block(body);
            self.line("}");
        } else {
            for statement in body {
                self.statement(statement);
            }
        }
        if let Some(update) = update {
            self.statement(update);
        }

        self.depth -= 1;
        self.loops.pop();
        self.line("}");

        if !init.is_empty() {
            self.depth -= 1;
            self.line("}");
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Jump {
    Break,
    Continue,
}

/// Does `body` contain this jump, aimed at the loop that owns `body`?
fn contains_jump(body: &[Stmt], jump: Jump) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::Break => jump == Jump::Break,
        StmtKind::Continue => jump == Jump::Continue,
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            contains_jump(then_body, jump)
                || else_body
                    .as_deref()
                    .is_some_and(|body| contains_jump(body, jump))
        }
        StmtKind::Block(body) => contains_jump(body, jump),
        // Jumps inside a nested loop belong to that loop.
        _ => false,
    })
}

/// Does the loop body declare a variable with a name that the update uses?
fn body_shadows(body: &[Stmt], update: &Stmt) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::Let { name, .. } => match &update.kind {
            StmtKind::Assign {
                name: target,
                value,
                ..
            } => target == name || uses_name(value, name),
            StmtKind::AssignElement {
                object,
                index,
                value,
                ..
            } => [object, index, value]
                .into_iter()
                .any(|part| uses_name(part, name)),
            StmtKind::AssignField { object, value, .. } => {
                uses_name(object, name) || uses_name(value, name)
            }
            StmtKind::Call(call) => uses_name(call, name),
            _ => false,
        },
        _ => false,
    })
}

/// The expressions directly inside this one.
fn children(expr: &Expr) -> Vec<&Expr> {
    match &expr.kind {
        ExprKind::Number(_)
        | ExprKind::Integer(_)
        | ExprKind::Boolean(_)
        | ExprKind::String(_)
        | ExprKind::Variable(_)
        | ExprKind::This
        | ExprKind::Null => Vec::new(),
        ExprKind::Unary { operand: inner, .. }
        | ExprKind::Widen(inner)
        | ExprKind::ToI32(inner)
        | ExprKind::ToStr(inner)
        | ExprKind::Length(inner)
        | ExprKind::Pop(inner)
        | ExprKind::Field { object: inner, .. }
        | ExprKind::Wrap(inner)
        | ExprKind::Unwrap(inner)
        | ExprKind::WidenNullable(inner)
        | ExprKind::IsNull { value: inner, .. } => vec![inner],
        ExprKind::Coalesce { left, right } => vec![left, right],
        ExprKind::ObjectLiteral { fields, .. } => fields.iter().map(|(_, value)| value).collect(),
        ExprKind::MethodCall { object, args, .. } => {
            std::iter::once(&**object).chain(args).collect()
        }
        ExprKind::Binary { left, right, .. } => vec![left, right],
        ExprKind::CharAt { object, index } | ExprKind::ElementAt { object, index } => {
            vec![object, index]
        }
        ExprKind::Push { object, value } => vec![object, value],
        ExprKind::Call { args: parts, .. }
        | ExprKind::New { args: parts, .. }
        | ExprKind::Concat(parts)
        | ExprKind::ArrayLiteral(parts) => parts.iter().collect(),
        ExprKind::Slice { object, start, end } => [Some(object), start.as_ref(), end.as_ref()]
            .into_iter()
            .flatten()
            .map(|child| &**child)
            .collect(),
    }
}

/// Does the expression mention this variable or function?
fn uses_name(expr: &Expr, name: &str) -> bool {
    let here = match &expr.kind {
        ExprKind::Variable(variable) => variable == name,
        ExprKind::Call { callee, .. } => callee == name,
        _ => false,
    };
    here || children(expr)
        .into_iter()
        .any(|child| uses_name(child, name))
}

/// Can evaluating this change something: does it call a function or a method that
/// modifies an array?
fn has_effects(expr: &Expr) -> bool {
    matches!(
        expr.kind,
        ExprKind::Call { .. }
            | ExprKind::MethodCall { .. }
            | ExprKind::New { .. }
            | ExprKind::Push { .. }
            | ExprKind::Pop(_)
    ) || children(expr).into_iter().any(has_effects)
}

/// The operator inside a compound assignment: `+` for `+=`.
fn binary_op(op: AssignOp) -> Option<BinaryOp> {
    match op {
        AssignOp::Set => None,
        AssignOp::Add => Some(BinaryOp::Add),
        AssignOp::Subtract => Some(BinaryOp::Subtract),
        AssignOp::Multiply => Some(BinaryOp::Multiply),
        AssignOp::Divide => Some(BinaryOp::Divide),
        AssignOp::Remainder => Some(BinaryOp::Remainder),
    }
}

fn variable(name: &str, ty: Type) -> Expr {
    Expr {
        ty,
        kind: ExprKind::Variable(name.to_string()),
    }
}

fn element_at(object: Expr, index: Expr, ty: &Type) -> Expr {
    Expr {
        ty: ty.clone(),
        kind: ExprKind::ElementAt {
            object: Box::new(object),
            index: Box::new(index),
        },
    }
}

/// `old op value`. On strings, `+` joins text.
fn combine(op: BinaryOp, old: Expr, value: Expr) -> Expr {
    Expr {
        ty: old.ty.clone(),
        kind: if old.ty == Type::String {
            ExprKind::Concat(vec![old, value])
        } else {
            ExprKind::Binary {
                op,
                left: Box::new(old),
                right: Box::new(value),
            }
        },
    }
}

/// If the assignment only adds text to the end of `name`, returns the parts
/// added. That covers `s += x` and also `s = s + x`, which would otherwise copy
/// the whole string every time.
fn appended<'a>(name: &str, op: AssignOp, value: &'a Expr) -> Option<&'a [Expr]> {
    match (op, &value.kind) {
        (AssignOp::Add, _) => Some(std::slice::from_ref(value)),
        (AssignOp::Set, ExprKind::Concat(parts)) => match &parts[0].kind {
            ExprKind::Variable(first) if first == name => Some(&parts[1..]),
            _ => None,
        },
        _ => None,
    }
}

impl Generator {
    fn expression(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Number(value) => number(*value),
            ExprKind::Integer(value) => value.to_string(),
            ExprKind::Boolean(value) => value.to_string(),
            // Using one of these by value would move it away, so the new owner
            // gets a clone. That copies only a handle.
            ExprKind::Variable(name) => match &expr.ty {
                Type::String | Type::Array(_) => format!("{}.clone()", rust_name(name)),
                Type::Nullable(inner) if !is_copy(inner) => {
                    format!("{}.clone()", rust_name(name))
                }
                // Written this way so that a method named `clone` in your code
                // cannot be confused with copying the handle.
                Type::Object(_) => {
                    self.uses_rc = true;
                    format!("Rc::clone(&{})", rust_name(name))
                }
                _ => rust_name(name),
            },
            ExprKind::Null => "None".to_string(),
            ExprKind::Wrap(inner) => format!("Some({})", self.expression(inner)),
            // The checker has proved that the value is there.
            ExprKind::Unwrap(inner) => {
                if is_copy(&expr.ty) {
                    format!("{}.unwrap()", self.borrowed(inner))
                } else {
                    format!("{}.unwrap()", self.expression(inner))
                }
            }
            ExprKind::WidenNullable(inner) => {
                format!("{}.map(f64::from)", self.expression(inner))
            }
            ExprKind::IsNull { value, negated } => {
                let test = if *negated { "is_some" } else { "is_none" };
                format!("{}.{test}()", self.borrowed(value))
            }
            ExprKind::Coalesce { left, right } => {
                // The closure `|| ...` runs only if `left` is `None`.
                let method = match right.ty {
                    Type::Nullable(_) => "or_else",
                    _ => "unwrap_or_else",
                };
                let left = self.expression(left);
                format!("{left}.{method}(|| {})", self.expression(right))
            }
            ExprKind::This => {
                self.uses_rc = true;
                format!("Rc::clone({})", self.reference(expr))
            }
            ExprKind::ObjectLiteral { name, fields } => self.object_value(name, fields),
            ExprKind::Field { object, field } => {
                let object = self.borrowed(object);
                format!("{object}.{}.get()", rust_name(field))
            }
            ExprKind::New { class, args } => {
                let args = self.list(args);
                format!("{}::new({args})", rust_name(class))
            }
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => {
                let object = self.borrowed(object);
                let args = self.list(args);
                format!("{object}.{}({args})", objects::method_name(method))
            }
            // Objects are equal only if they are the very same one.
            ExprKind::Binary {
                op: op @ (BinaryOp::Equal | BinaryOp::NotEqual),
                left,
                right,
            } if is_object(&left.ty) => {
                self.uses_rc = true;
                let compare = if matches!(left.ty, Type::Nullable(_)) {
                    self.uses_same = true;
                    "__same"
                } else {
                    "Rc::ptr_eq"
                };
                let not = if *op == BinaryOp::NotEqual { "!" } else { "" };
                let left = self.reference(left);
                format!("{not}{compare}({left}, {})", self.reference(right))
            }
            ExprKind::Unary { op, operand } => {
                let operator = match op {
                    UnaryOp::Negate => "-",
                    UnaryOp::Not => "!",
                };
                // `-(-x)` rather than `--x`.
                let parens = precedence(operand) <= UNARY;
                format!("{operator}{}", self.wrap(operand, parens))
            }
            ExprKind::Binary {
                op: BinaryOp::Divide,
                left,
                right,
            } if !is_nonzero_literal(left) && !is_nonzero_literal(right) => {
                self.uses_div = true;
                let left = self.expression(left);
                format!("__div({left}, {})", self.expression(right))
            }
            ExprKind::Binary {
                op: BinaryOp::Remainder,
                left,
                right,
            } if left.ty == Type::Number => {
                self.uses_rem = true;
                let left = self.expression(left);
                format!("__rem({left}, {})", self.expression(right))
            }
            ExprKind::Binary {
                op: op @ (BinaryOp::Equal | BinaryOp::NotEqual),
                left,
                right,
            } if literal_text(left).is_some() != literal_text(right).is_some() => {
                // `s == "a"` compares directly, without building a `Str` for "a".
                // Equality is symmetric, so the literal can always go last.
                let (value, text) = match literal_text(right) {
                    Some(text) => (left, text),
                    None => (right, literal_text(left).expect("one side is a literal")),
                };
                format!("{} {} {text:?}", self.comparand(value), symbol(*op))
            }
            ExprKind::Binary { op, left, right } => {
                let own = binary_precedence(*op);
                // Rust rejects chains like `a < b == c` without parentheses.
                let left_parens =
                    precedence(left) < own || (own == COMPARISON && precedence(left) == own);
                // Operators group from the left, so an equal one on the right
                // needs parentheses: `a - (b - c)`.
                let right_parens = precedence(right) <= own;
                // Comparing two strings only reads them.
                let (left, right) = if left.ty == Type::String {
                    (self.comparand(left), self.comparand(right))
                } else {
                    (self.wrap(left, left_parens), self.wrap(right, right_parens))
                };
                format!("{left} {} {right}", symbol(*op))
            }
            ExprKind::Call { callee, args } => {
                let args = self.list(args);
                format!("{}({args})", rust_name(callee))
            }
            ExprKind::Widen(inner) => format!("f64::from({})", self.expression(inner)),
            ExprKind::ToI32(inner) => {
                self.uses_to_i32 = true;
                format!("__to_i32({})", self.expression(inner))
            }
            ExprKind::String(units) => {
                self.uses_str = true;
                string_literal(units)
            }
            ExprKind::Concat(parts) => self.joined(parts),
            ExprKind::ToStr(inner) => {
                self.uses_str = true;
                format!("Str::from({})", self.expression(inner))
            }
            ExprKind::Length(object) => format!("{}.length()", self.borrowed(object)),
            ExprKind::ArrayLiteral(items) => {
                self.uses_array = true;
                if items.is_empty() {
                    "Array::new()".to_string()
                } else {
                    let items: Vec<String> =
                        items.iter().map(|item| self.expression(item)).collect();
                    format!("Array::from_vec(vec![{}])", items.join(", "))
                }
            }
            ExprKind::ElementAt { object, index } => {
                let object = self.borrowed(object);
                format!("{object}.get({})", self.expression(index))
            }
            ExprKind::Push { object, value } => {
                let object = self.borrowed(object);
                format!("{object}.push({})", self.expression(value))
            }
            ExprKind::Pop(object) => format!("{}.pop()", self.borrowed(object)),
            ExprKind::CharAt { object, index } => {
                let object = self.borrowed(object);
                format!("{object}.get({})", self.expression(index))
            }
            ExprKind::Slice { object, start, end } => match (start, end) {
                (None, _) => self.expression(object),
                (Some(start), None) => {
                    let object = self.borrowed(object);
                    format!("{object}.slice_from({})", self.expression(start))
                }
                (Some(start), Some(end)) => {
                    let object = self.borrowed(object);
                    let start = self.expression(start);
                    format!("{object}.slice({start}, {})", self.expression(end))
                }
            },
        }
    }

    /// Comma-separated expressions.
    fn list(&mut self, items: &[Expr]) -> String {
        let items: Vec<String> = items.iter().map(|item| self.expression(item)).collect();
        items.join(", ")
    }

    /// A `&Rc<..>` to an object.
    fn reference(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            // In a method, `self` already is a reference.
            ExprKind::This if !self.in_constructor => "self".to_string(),
            _ => format!("&{}", self.borrowed(expr)),
        }
    }

    /// A side of `==`. Both sides must have the same type, so an unwrapped value
    /// cannot be a reference to one.
    fn comparand(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Unwrap(_) => self.expression(expr),
            _ => self.borrowed(expr),
        }
    }

    /// An expression that is only read, so a variable needs no clone.
    fn borrowed(&mut self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::This if self.in_constructor => "this".to_string(),
            ExprKind::This => "self".to_string(),
            ExprKind::Variable(name) => rust_name(name),
            // `as_ref` looks inside the `Option` without taking the value out.
            ExprKind::Unwrap(inner) if !is_copy(&expr.ty) => {
                format!("{}.as_ref().unwrap()", self.borrowed(inner))
            }
            _ => self.expression(expr),
        }
    }

    /// One string made of these parts.
    fn joined(&mut self, parts: &[Expr]) -> String {
        if let [only] = parts {
            return self.expression(only);
        }
        self.uses_str = true;
        let parts: Vec<String> = parts
            .iter()
            .map(|part| format!("&{}", self.borrowed(part)))
            .collect();
        format!("Str::concat(&[{}])", parts.join(", "))
    }

    fn type_text(&mut self, ty: &Type) -> String {
        let name = match ty {
            Type::Number => "f64",
            Type::I32 => "i32",
            Type::Boolean => "bool",
            Type::String => {
                self.uses_str = true;
                "Str"
            }
            Type::Array(element) => {
                self.uses_array = true;
                return format!("Array<{}>", self.type_text(element));
            }
            Type::Nullable(inner) => return format!("Option<{}>", self.type_text(inner)),
            // An object is shared through an `Rc`, like a JS reference.
            Type::Object(name) => {
                self.uses_rc = true;
                return format!("Rc<{}>", rust_name(name));
            }
            Type::Void => "()",
        };
        name.to_string()
    }

    fn wrap(&mut self, expr: &Expr, parens: bool) -> String {
        let text = self.expression(expr);
        if parens { format!("({text})") } else { text }
    }
}

/// Values that Rust copies freely, with no `clone`.
fn is_copy(ty: &Type) -> bool {
    match ty {
        Type::Number | Type::I32 | Type::Boolean => true,
        Type::Nullable(inner) => is_copy(inner),
        _ => false,
    }
}

/// An object, or an object that may be null.
fn is_object(ty: &Type) -> bool {
    match ty {
        Type::Object(_) => true,
        Type::Nullable(inner) => is_object(inner),
        _ => false,
    }
}

/// The text of a string literal that can be written as a Rust literal.
fn literal_text(expr: &Expr) -> Option<String> {
    match &expr.kind {
        ExprKind::String(units) => String::from_utf16(units).ok(),
        _ => None,
    }
}

fn string_literal(units: &[u16]) -> String {
    match String::from_utf16(units) {
        // The debug format is a valid Rust string literal, escapes included.
        Ok(text) => format!("Str::new({text:?})"),
        // Unpaired surrogates cannot appear in a Rust string.
        Err(_) => {
            let units: Vec<String> = units.iter().map(|unit| format!("{unit:#06x}")).collect();
            format!("Str::from_units(vec![{}])", units.join(", "))
        }
    }
}

/// Every `number` is an `f64`, so literals need a decimal point: `2.0`.
fn number(value: f64) -> String {
    if value.is_infinite() {
        // A literal too large for f64, such as 1e999.
        "f64::INFINITY".to_string()
    } else {
        // The debug format always includes a `.0` or an exponent.
        format!("{value:?}")
    }
}

const COMPARISON: u8 = 3;
const UNARY: u8 = 6;
const ATOM: u8 = 7;

/// Higher binds tighter. These are Rust's rules, which differ from JS: Rust puts
/// all comparison operators on one level.
fn binary_precedence(op: BinaryOp) -> u8 {
    match op {
        BinaryOp::Or => 1,
        BinaryOp::And => 2,
        BinaryOp::Equal
        | BinaryOp::NotEqual
        | BinaryOp::Less
        | BinaryOp::LessEqual
        | BinaryOp::Greater
        | BinaryOp::GreaterEqual => COMPARISON,
        BinaryOp::Add | BinaryOp::Subtract => 4,
        BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Remainder => 5,
    }
}

/// A literal other than zero. A division with one on either side is safe from
/// the compiler bug described at `DIV`.
fn is_nonzero_literal(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Number(value) => *value != 0.0,
        ExprKind::Unary {
            op: UnaryOp::Negate,
            operand,
        } => is_nonzero_literal(operand),
        _ => false,
    }
}

fn precedence(expr: &Expr) -> u8 {
    match &expr.kind {
        // Written as a call to `__rem`.
        ExprKind::Binary {
            op: BinaryOp::Remainder,
            left,
            ..
        } if left.ty == Type::Number => ATOM,
        // Written as a call to `Rc::ptr_eq`, negated for `!==`.
        ExprKind::Binary { op, left, .. } if is_object(&left.ty) => {
            if *op == BinaryOp::NotEqual {
                UNARY
            } else {
                ATOM
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Divide,
            left,
            right,
        } if !is_nonzero_literal(left) && !is_nonzero_literal(right) => ATOM,
        ExprKind::Binary { op, .. } => binary_precedence(*op),
        ExprKind::Unary { .. } => UNARY,
        // A negative literal starts with an operator.
        ExprKind::Integer(value) if *value < 0 => UNARY,
        ExprKind::Number(value) if value.is_sign_negative() => UNARY,
        ExprKind::Number(_)
        | ExprKind::Integer(_)
        | ExprKind::Boolean(_)
        | ExprKind::Variable(_)
        | ExprKind::Call { .. }
        | ExprKind::Widen(_)
        | ExprKind::ToI32(_)
        | ExprKind::String(_)
        | ExprKind::Concat(_)
        | ExprKind::ToStr(_)
        | ExprKind::Length(_)
        | ExprKind::CharAt { .. }
        | ExprKind::Slice { .. }
        | ExprKind::ArrayLiteral(_)
        | ExprKind::ElementAt { .. }
        | ExprKind::Push { .. }
        | ExprKind::Pop(_)
        | ExprKind::This
        | ExprKind::ObjectLiteral { .. }
        | ExprKind::Field { .. }
        | ExprKind::New { .. }
        | ExprKind::MethodCall { .. }
        | ExprKind::Null
        | ExprKind::Wrap(_)
        | ExprKind::Unwrap(_)
        | ExprKind::WidenNullable(_)
        | ExprKind::IsNull { .. }
        | ExprKind::Coalesce { .. } => ATOM,
    }
}

fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
    }
}
