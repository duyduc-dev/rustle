//! Turns the checked tree into Rust source text, using plain string building.

mod closures;
mod dom;
mod names;
mod objects;
mod recursion;
mod stops;
mod switch;
mod unions;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use tsrs_checker::typed::{
    AssignOp, BinaryOp, Expr, ExprKind, Function, Param, Program, Stmt, StmtKind, Type, UnaryOp,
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
    /// The file uses the page: the browser runtime, as `mod __web`.
    pub needs_web: bool,
    /// The file has exports, and therefore uses `mod __stops`.
    pub has_exports: bool,
    /// Pairs of (line in `rust`, line in the source), ordered by the first.
    pub source_lines: Vec<(u32, u32)>,
    /// The line of `rust` where the helper functions start, which come from no
    /// line of the source.
    helpers_line: u32,
}

impl Generated {
    /// The source line behind a line of `rust`, if there is one.
    pub fn source_line(&self, rust_line: u32) -> Option<u32> {
        if rust_line >= self.helpers_line {
            return None;
        }
        // The number of entries at or before this line.
        let before = self
            .source_lines
            .partition_point(|&(line, _)| line <= rust_line);
        Some(self.source_lines.get(before.checked_sub(1)?)?.1)
    }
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
        uses_captured: false,
        unions: BTreeMap::new(),
        union_names: program.union_names.clone(),
        type_names: program
            .types
            .iter()
            .map(|declaration| declaration.name.clone())
            .collect(),
        tags: program
            .types
            .iter()
            .filter_map(|declaration| Some((declaration.name.clone(), declaration.tag.clone()?)))
            .collect(),
        field_types: program
            .types
            .iter()
            .flat_map(|declaration| {
                declaration.fields.iter().map(|field| {
                    let key = (declaration.name.clone(), field.name.clone());
                    (key, field.ty.clone())
                })
            })
            .collect(),
        kinds_asked: BTreeSet::new(),
        uses_chained: false,
        uses_dom: program.uses_dom,
        page_types: BTreeSet::new(),
        holding_functions: recursion::types_holding_functions(program),
        class: None,
        recursive: recursion::functions_to_check(program),
        cyclic_types: recursion::types_in_cycles(program),
        in_constructor: false,
        this_is_local: false,
        in_closure: false,
        current_line: 0,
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
    // Which unions exist is only known once the rest has been written.
    let unions_at = generator.out.len();
    for declaration in &program.types {
        generator.line("");
        generator.type_declaration(declaration);
    }
    for function in &program.functions {
        generator.line("");
        generator.function(function);
    }
    // Source line 0 does not exist: it marks where the helpers start.
    generator.mark(0);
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
    let unions = generator.union_declarations();
    // The browser runtime works with strings.
    generator.uses_str |= generator.uses_dom;
    // Before the header, which is higher up: this position stays right.
    generator.out.insert_str(unions_at, &unions);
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
        (generator.uses_captured, "Captured"),
        (generator.uses_chained, "Chained"),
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
    if generator.uses_dom {
        header.push_str("\nmod __web;\n");
        for name in &generator.page_types {
            header.push_str(&format!("use __web::{name};\n"));
        }
    }
    generator.out.insert_str(header_end, &header);
    let (rust, mut source_lines) = take_marks(&generator.out);
    let helpers_line = source_lines
        .iter()
        .find(|&&(_, source)| source == 0)
        .map_or(u32::MAX, |&(line, _)| line);
    source_lines.retain(|&(_, source)| source != 0);
    Generated {
        rust,
        needs_runtime: !runtime_types.is_empty(),
        needs_web: generator.uses_dom,
        has_exports,
        source_lines,
        helpers_line,
    }
}

/// Brackets a source line number inside the generated text. These control
/// characters cannot appear otherwise: string literals escape them.
const MARK_START: char = '\u{1}';
const MARK_END: char = '\u{2}';

/// Removes the marks from the finished text, and returns for each one the line of
/// the Rust file it was on, with its source line.
fn take_marks(text: &str) -> (String, Vec<(u32, u32)>) {
    let mut clean = String::with_capacity(text.len());
    let mut found = Vec::new();
    for (number, line) in (1..).zip(text.split_inclusive('\n')) {
        let mut rest = line;
        while let Some((before, after)) = rest.split_once(MARK_START) {
            let (source, after) = after.split_once(MARK_END).expect("marks are whole");
            clean.push_str(before);
            found.push((number, source.parse().expect("a line number")));
            rest = after;
        }
        clean.push_str(rest);
    }
    (clean, found)
}

/// How `break` and `continue` must be written inside one particular loop or
/// `switch`.
#[derive(Clone)]
struct LoopLabels {
    /// Set when `break` must name what it leaves.
    on_break: Option<String>,
    /// Set when `continue` must be written another way, as this statement.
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
    uses_captured: bool,
    /// The enums for the unions in the file, by name.
    unions: BTreeMap<String, unions::UnionUse>,
    /// The names the source gives unions of objects.
    union_names: Vec<(String, Vec<String>)>,
    type_names: HashSet<String>,
    /// The `kind` of each object type that has one.
    tags: HashMap<String, String>,
    /// The type of each field, by object type and field name.
    field_types: HashMap<(String, String), Type>,
    /// Object types whose `kind` is read.
    kinds_asked: BTreeSet<String>,
    uses_chained: bool,
    /// The program runs in a page.
    uses_dom: bool,
    /// The browser types the file names.
    page_types: BTreeSet<&'static str>,
    /// The object types through which a function can be reached.
    holding_functions: HashSet<String>,
    /// The class whose methods are being written.
    class: Option<String>,
    /// Recursive functions that start with a stack check.
    recursive: HashSet<String>,
    /// Types whose objects can form chains.
    cyclic_types: recursion::CyclicTypes,
    in_constructor: bool,
    /// Where `this` is a local variable called `this`, not `self`.
    this_is_local: bool,
    in_closure: bool,
    /// The source line of the code being written.
    current_line: usize,
}

impl Generator {
    /// Writes one line, or several if the text has newlines, at the current
    /// indentation.
    fn line(&mut self, text: &str) {
        for part in text.split('\n') {
            if !part.is_empty() {
                for _ in 0..self.depth {
                    self.out.push_str("    ");
                }
                self.out.push_str(part);
            }
            self.out.push('\n');
        }
    }

    /// Records that the Rust written from here on comes from this source line.
    fn mark(&mut self, source_line: usize) {
        self.current_line = source_line;
        self.out
            .push_str(&format!("{MARK_START}{source_line}{MARK_END}"));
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
        let returns = self.type_text(&function.return_type);
        self.signature(false, &name, &params, &function.return_type, &returns);
        self.stack_check(&function.name);
        self.share_parameters(&function.params);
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

    /// Parameters that closures share and something assigns move into cells.
    fn share_parameters(&mut self, params: &[Param]) {
        for param in params.iter().filter(|param| param.shared) {
            let name = rust_name(&param.name);
            let (ty, cell) = self.cell(&param.ty);
            self.depth += 1;
            self.line(&format!("let {name}: {ty} = Rc::new({cell}::new({name}));"));
            self.depth -= 1;
        }
    }

    /// The type of a shared variable, and the kind of cell inside it.
    fn cell(&mut self, ty: &Type) -> (String, &'static str) {
        self.uses_rc = true;
        let cell = self.cell_kind(ty);
        (format!("Rc<{cell}<{}>>", self.type_text(ty)), cell)
    }

    /// `Cell` for values Rust copies, the runtime's `Field` for the others.
    fn cell_kind(&mut self, ty: &Type) -> &'static str {
        if is_copy(ty) {
            self.uses_cell = true;
            "Cell"
        } else {
            self.uses_field = true;
            "Field"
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

    /// The function JavaScript calls. It records that a call is under way, and
    /// checks and converts values: JS would silently turn 2.5 into 2 for an
    /// `i32`, and `Str` is not a type it knows.
    fn entry_wrapper(&mut self, function: &Function) {
        let converted = function.return_type == Type::String
            || function
                .params
                .iter()
                .any(|param| matches!(&param.ty, Type::I32 | Type::String));
        self.line(if converted {
            "// Called from JavaScript: checks and converts the values."
        } else {
            "// Called from JavaScript."
        });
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
        // In a page, calls can overlap, so each one says which call it is.
        let (enter, leave) = if self.uses_dom {
            ("let __call = __web::enter();", "__web::leave(__call);")
        } else {
            ("__stops::enter();", "__stops::leave();")
        };
        self.depth += 1;
        self.line(enter);
        if function.return_type == Type::Void {
            self.line(&format!("{call};"));
            self.line(leave);
        } else {
            self.line(&format!("let __result = {call};"));
            self.line(leave);
            self.line("__result");
        }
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
                shared,
                value,
            } => {
                let mutable = if *mutable { "mut " } else { "" };
                let mut value = self.expression(value);
                let ty = if *shared {
                    let (ty, cell) = self.cell(ty);
                    value = format!("Rc::new({cell}::new({value}))");
                    ty
                } else {
                    self.type_text(ty)
                };
                self.line(&format!(
                    "let {mutable}{}: {ty} = {value};",
                    rust_name(name)
                ));
            }
            StmtKind::Assign {
                name,
                shared: true,
                op,
                value,
            } => self.shared_assignment(name, *op, value),
            StmtKind::Assign {
                name, op, value, ..
            } => {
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
                shared,
                iterable,
                body,
            } => {
                let mutable = if *mutable { "mut " } else { "" };
                let iterable_type = iterable.ty.clone();
                let iterable = self.borrowed(iterable);
                // Inside a `switch`, `continue` may have to name this loop.
                let label = continues_in_switch(body).then(|| {
                    self.loop_count += 1;
                    format!("'loop{}", self.loop_count)
                });
                let before = label
                    .as_ref()
                    .map_or(String::new(), |label| format!("{label}: "));
                self.line(&format!(
                    "{before}for {mutable}{} in {iterable}.iter() {{",
                    rust_name(name)
                ));
                // Otherwise `break` and `continue` mean the same as in the source.
                self.loops.push(LoopLabels {
                    on_break: None,
                    on_continue: label.map(|label| format!("continue {label};")),
                });
                if *shared {
                    // A new cell each time around.
                    let ty = match &iterable_type {
                        Type::Array(element) => (**element).clone(),
                        // Going through a string gives strings.
                        other => other.clone(),
                    };
                    let (ty, cell) = self.cell(&ty);
                    let name = rust_name(name);
                    self.depth += 1;
                    self.line(&format!("let {name}: {ty} = Rc::new({cell}::new({name}));"));
                    self.depth -= 1;
                }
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
                if call.starts_with('{') {
                    // A statement starting with `{` would be read as a block.
                    self.line(&format!("let _ = {call};"));
                } else {
                    self.line(&format!("{call};"));
                }
            }
            StmtKind::If {
                condition,
                then_body,
                else_body,
            } => self.if_chain(condition, then_body, else_body.as_deref()),
            StmtKind::Loop {
                rebind,
                init,
                condition,
                update,
                body,
            } => self.loop_statement(
                statement.line,
                rebind,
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
            StmtKind::Switch {
                subject,
                cases,
                exhaustive,
            } => self.switch(subject, cases, *exhaustive),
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
                    Some(statement) => self.line(&statement),
                    None => self.line("continue;"),
                }
            }
            StmtKind::Return(value) => match value {
                // The last line of a constructor hands over the new object.
                Some(Expr {
                    kind: ExprKind::This,
                    ..
                }) if self.in_constructor && !self.in_closure => self.line("return this;"),
                Some(value) => {
                    let value = self.expression(value);
                    self.line(&format!("return {value};"));
                }
                None => self.line("return;"),
            },
        }
    }

    /// `name op value` where `name` is a shared variable.
    fn shared_assignment(&mut self, name: &str, op: AssignOp, value: &Expr) {
        let target = rust_name(name);
        if value.ty == Type::String
            && let Some(added) = appended(name, op, value)
            && !added.iter().any(has_effects)
        {
            let added = self.joined(added);
            self.line(&format!("{target}.append({added});"));
            return;
        }
        let new = match binary_op(op) {
            // Read, then evaluate the value, then write: the order JS uses.
            Some(op) => {
                let old = Expr {
                    ty: value.ty.clone(),
                    kind: ExprKind::SharedVariable(name.to_string()),
                };
                self.expression(&combine(op, old, value.clone()))
            }
            None => self.expression(value),
        };
        self.line(&format!("{target}.set({new});"));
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
        rebind: &[String],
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

        // A plain `continue` would skip what is written after the body.
        let has_tail = update.is_some() || !rebind.is_empty();
        let labeled_body = has_tail && contains_jump(body, Jump::Continue);
        // Inside a labeled block, Rust requires `break` to name its target.
        let breaks_by_name = labeled_body && contains_jump(body, Jump::Break);
        // And so does `continue`, which a `switch` may put inside such a block.
        let continues_by_name = !labeled_body && continues_in_switch(body);
        let labeled_loop = breaks_by_name || continues_by_name;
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
        let on_continue = if labeled_body {
            // Leaving the labeled block skips the rest of the body but still
            // runs the update that follows it.
            Some(format!("break {body_label};"))
        } else {
            continues_by_name.then(|| format!("continue {loop_label};"))
        };
        self.loops.push(LoopLabels {
            on_break: breaks_by_name.then_some(loop_label),
            on_continue,
        });
        self.depth += 1;

        if labeled_body {
            self.line(&format!("{body_label}: {{"));
            self.block(body);
            self.line("}");
        } else if update.is_some_and(|update| body_shadows(body, update))
            || rebind.iter().any(|name| declares(body, name))
        {
            // Without braces, the update would see the body's variable.
            self.line("{");
            self.block(body);
            self.line("}");
        } else {
            for statement in body {
                self.statement(statement);
            }
        }
        // As with `let` in JS, the next round gets new variables, so closures
        // made in this one keep seeing these.
        for name in rebind {
            let name = rust_name(name);
            self.line(&format!("{name} = Rc::new((*{name}).clone());"));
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
        // A `break` in a `switch` leaves only that, but `continue` goes on to
        // the loop.
        StmtKind::Switch { cases, .. } => {
            jump == Jump::Continue && cases.iter().any(|case| contains_jump(&case.body, jump))
        }
        // Jumps inside a nested loop belong to that loop.
        _ => false,
    })
}

/// Is there a `continue` for this loop inside a `switch`?
fn continues_in_switch(body: &[Stmt]) -> bool {
    body.iter().any(|statement| match &statement.kind {
        StmtKind::If {
            then_body,
            else_body,
            ..
        } => {
            continues_in_switch(then_body) || else_body.as_deref().is_some_and(continues_in_switch)
        }
        StmtKind::Block(body) => continues_in_switch(body),
        StmtKind::Switch { cases, .. } => cases
            .iter()
            .any(|case| contains_jump(&case.body, Jump::Continue)),
        _ => false,
    })
}

/// Does the loop body itself declare a variable with this name?
fn declares(body: &[Stmt], name: &str) -> bool {
    body.iter()
        .any(|statement| matches!(&statement.kind, StmtKind::Let { name: declared, .. } if declared == name))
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
        | ExprKind::SharedVariable(_)
        // What is inside an arrow function runs later, if at all.
        | ExprKind::Arrow(_)
        | ExprKind::FunctionRef(_)
        | ExprKind::This
        | ExprKind::Null => Vec::new(),
        ExprKind::Apply { callee, args } => std::iter::once(&**callee).chain(args).collect(),
        ExprKind::ArrayCall {
            object,
            callback,
            initial,
            ..
        } => [Some(object), Some(callback), initial.as_ref()]
            .into_iter()
            .flatten()
            .map(|child| &**child)
            .collect(),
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
        | ExprKind::Convert(inner)
        | ExprKind::Kind(inner)
        | ExprKind::SharedField { object: inner, .. }
        | ExprKind::IsType { value: inner, .. }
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
        | ExprKind::ArrayLiteral(parts)
        | ExprKind::Dom { args: parts, .. } => parts.iter().collect(),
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
        ExprKind::Variable(variable) | ExprKind::SharedVariable(variable) => variable == name,
        ExprKind::FunctionRef(function) => function == name,
        ExprKind::Call { callee, .. } => callee == name,
        ExprKind::Arrow(arrow) => arrow.captures.iter().any(|capture| capture.name == name),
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
            | ExprKind::Apply { .. }
            | ExprKind::ArrayCall { .. }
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
            ExprKind::Variable(first) | ExprKind::SharedVariable(first) if first == name => {
                Some(&parts[1..])
            }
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
                Type::String
                | Type::Array(_)
                | Type::Element
                | Type::Input
                | Type::KeyboardEvent => {
                    format!("{}.clone()", rust_name(name))
                }
                Type::Union(_) | Type::Tagged(_) if !is_copy(&expr.ty) => {
                    format!("{}.clone()", rust_name(name))
                }
                Type::Nullable(inner) if !is_copy(inner) => {
                    format!("{}.clone()", rust_name(name))
                }
                // Written this way so that a method named `clone` in your code
                // cannot be confused with copying the handle.
                Type::Object(_) | Type::Function { .. } => {
                    self.uses_rc = true;
                    format!("Rc::clone(&{})", rust_name(name))
                }
                _ => rust_name(name),
            },
            ExprKind::SharedVariable(name) => format!("{}.get()", rust_name(name)),
            ExprKind::Arrow(arrow) => self.stored_arrow(arrow),
            ExprKind::FunctionRef(name) => {
                self.uses_rc = true;
                format!("Rc::new({})", rust_name(name))
            }
            ExprKind::Apply { callee, args } => {
                let function = self.borrowed(callee);
                // A closure written in place needs parentheses to be called.
                let function = match callee.kind {
                    ExprKind::Arrow(_) | ExprKind::FunctionRef(_) => format!("({function})"),
                    _ => function,
                };
                format!("{function}({})", self.list(args))
            }
            ExprKind::ArrayCall {
                object,
                method,
                callback,
                index,
                initial,
            } => self.array_call(
                object,
                *method,
                callback,
                index.as_ref(),
                initial.as_deref(),
            ),
            ExprKind::Dom { op, args } => self.dom(*op, args),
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
            ExprKind::Convert(inner) => self.conversion(inner, &expr.ty),
            ExprKind::Kind(object) => self.kind(object),
            ExprKind::SharedField { object, field } => self.shared_field(object, field, &expr.ty),
            ExprKind::IsType {
                value,
                member,
                negated,
            } => self.type_check(value, member, *negated),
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
                // Comparing two strings or elements only reads them.
                let (left, right) = if matches!(left.ty, Type::String | Type::Element | Type::Input)
                {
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
                // A narrowed union has the same text as the value it came from.
                let inner = match &inner.kind {
                    ExprKind::Convert(whole)
                        if matches!(inner.ty, Type::Union(_))
                            && matches!(whole.ty, Type::Union(_)) =>
                    {
                        whole
                    }
                    _ => inner,
                };
                match &inner.ty {
                    Type::Union(members) => self.union_text(inner, members),
                    _ => format!("Str::from({})", self.expression(inner)),
                }
            }
            ExprKind::Length(object) => format!("{}.length()", self.borrowed(object)),
            ExprKind::ArrayLiteral(items) => {
                self.uses_array = true;
                if items.is_empty() {
                    "Array::new()".to_string()
                } else {
                    let items: Vec<String> =
                        items.iter().map(|item| self.array_item(item)).collect();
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

    /// An item of an array literal. Every closure has a type of its own, so a
    /// new one must say which function type it is meant as.
    fn array_item(&mut self, item: &Expr) -> String {
        match &item.kind {
            ExprKind::Arrow(_) | ExprKind::FunctionRef(_) => {
                let value = self.expression(item);
                format!("{value} as {}", self.type_text(&item.ty))
            }
            ExprKind::Wrap(inner) => format!("Some({})", self.array_item(inner)),
            _ => self.expression(item),
        }
    }

    /// Comma-separated expressions.
    fn list(&mut self, items: &[Expr]) -> String {
        let items: Vec<String> = items.iter().map(|item| self.expression(item)).collect();
        items.join(", ")
    }

    /// A `&Rc<..>` to an object.
    fn reference(&mut self, expr: &Expr) -> String {
        // Taking an object out of a union already gives a reference.
        if let ExprKind::Convert(value) = &expr.kind
            && let Some(lent) = self.lent_object(value, &expr.ty)
        {
            return lent;
        }
        match &expr.kind {
            // In a method, `self` already is a reference.
            ExprKind::This if !self.this_is_local => "self".to_string(),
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
            ExprKind::This if self.this_is_local => "this".to_string(),
            ExprKind::This => "self".to_string(),
            ExprKind::Variable(name) => rust_name(name),
            ExprKind::Convert(value) => match self.lent_object(value, &expr.ty) {
                Some(lent) => lent,
                None => self.expression(expr),
            },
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
            Type::Function { params, returns } => {
                self.uses_rc = true;
                let params: Vec<String> = params.iter().map(|ty| self.type_text(ty)).collect();
                let returns = match **returns {
                    Type::Void => String::new(),
                    _ => format!(" -> {}", self.type_text(returns)),
                };
                // `dyn Fn`: any closure or function with this signature.
                return format!("Rc<dyn Fn({}){returns}>", params.join(", "));
            }
            Type::Union(members) => return self.union_type(members),
            Type::Tagged(_) => {
                let members = unions::members_of(ty).expect("a union");
                return self.union_type(&members);
            }
            Type::Element => {
                self.page_types.insert("HTMLElement");
                "HTMLElement"
            }
            Type::Input => {
                self.page_types.insert("HTMLInputElement");
                "HTMLInputElement"
            }
            Type::KeyboardEvent => {
                self.page_types.insert("KeyboardEvent");
                "KeyboardEvent"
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
        Type::Union(members) => members.iter().all(is_copy),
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
        ExprKind::IsType { negated: true, .. } => UNARY,
        // A negative literal starts with an operator.
        ExprKind::Integer(value) if *value < 0 => UNARY,
        ExprKind::Number(value) if value.is_sign_negative() => UNARY,
        ExprKind::Number(_)
        | ExprKind::Integer(_)
        | ExprKind::Boolean(_)
        | ExprKind::Variable(_)
        | ExprKind::SharedVariable(_)
        | ExprKind::Arrow(_)
        | ExprKind::Dom { .. }
        | ExprKind::FunctionRef(_)
        | ExprKind::Apply { .. }
        | ExprKind::ArrayCall { .. }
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
        | ExprKind::Convert(_)
        | ExprKind::Kind(_)
        | ExprKind::SharedField { .. }
        | ExprKind::IsType { .. }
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
