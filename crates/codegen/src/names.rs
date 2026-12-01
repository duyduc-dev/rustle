//! The Rust spelling of source names.

/// Words that are ordinary names in TS but keywords in Rust. Rust lets us use
/// them as names when written `r#match`.
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// Names that cannot be written with `r#` (the first four), or that Rust would
/// read as a pattern instead of a new variable (the rest). They are renamed.
/// Source names may not start with `__`, so the new name cannot collide.
const RENAMED: &[&str] = &[
    "crate", "self", "Self", "super", "Err", "None", "Ok", "Some", "_",
];

/// The Rust spelling of a source name.
pub fn rust_name(name: &str) -> String {
    if RENAMED.contains(&name) {
        format!("__{name}")
    } else if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

/// The Rust name of a variable declared at the top of the file. Source names may
/// not start with `__`, so it clashes with nothing.
pub(crate) fn global_name(name: &str) -> String {
    format!("__g_{name}")
}
