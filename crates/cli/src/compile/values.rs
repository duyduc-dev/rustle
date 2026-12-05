//! `export const a = 5;`: the loader and its types get a name `a` that holds the
//! value once the program has started, and again after a restart.
//!
//! The Wasm side has a function `__tsrs_value_a` for each such name. The loader
//! that wasm-bindgen writes starts an instance in two places, both with
//! `wasm.__wbindgen_start();`, and `a` is read right after each.

use std::path::Path;

const PREFIX: &str = "__tsrs_value_";

/// The names with a getter in `text`, which is a loader or its types.
fn value_names(text: &str) -> Vec<String> {
    let exported = format!("export function {PREFIX}");
    text.lines()
        .filter_map(|line| line.strip_prefix(&exported))
        .filter_map(|rest| rest.split('(').next())
        .map(str::to_string)
        .collect()
}

/// The loader with `export let a;` and the lines that fill it.
pub fn patch_loader(loader: &str) -> String {
    let names = value_names(loader);
    if names.is_empty() {
        return loader.to_string();
    }
    let mut out = String::new();
    for line in loader.lines() {
        out.push_str(line);
        out.push('\n');
        if line.trim() == "wasm.__wbindgen_start();" {
            let indent = &line[..line.len() - line.trim_start().len()];
            for name in &names {
                out.push_str(&format!("{indent}{name} = {PREFIX}{name}();\n"));
            }
        }
    }
    for name in &names {
        out.push_str(&format!("export let {name};\n"));
    }
    out
}

/// The types with `export let a: T;` for each `__tsrs_value_a(): T`.
pub fn patch_types(types: &str) -> String {
    let exported = format!("export function {PREFIX}");
    let mut out = types.to_string();
    for line in types.lines() {
        let Some(rest) = line.strip_prefix(&exported) else {
            continue;
        };
        let Some((name, after)) = rest.split_once("(): ") else {
            continue;
        };
        out.push_str(&format!(
            "export let {name}: {};\n",
            after.trim_end_matches(';')
        ));
    }
    out
}

/// Patches the files of the package, if the program exports values.
pub fn patch_package(pkg: &Path, name: &str) -> Result<(), String> {
    for (file, patch) in [
        (format!("{name}.js"), patch_loader as fn(&str) -> String),
        (format!("{name}.d.ts"), patch_types),
    ] {
        let path = pkg.join(file);
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let patched = patch(&text);
        if patched != text {
            std::fs::write(&path, patched)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOADER: &str = "import x from 'y';\n\
export function __tsrs_value_a() {\n    return 1;\n}\n\
function __wbg_reset_state () {\n    wasm = 1;\n    wasm.__wbindgen_start();\n}\n\
function __wbg_finalize_init(instance, module) {\n    wasm.__wbindgen_start();\n    return wasm;\n}\n";

    #[test]
    fn the_loader_fills_each_value_after_each_start() {
        let patched = patch_loader(LOADER);
        assert_eq!(patched.matches("a = __tsrs_value_a();").count(), 2);
        assert!(patched.ends_with("export let a;\n"));
        // The line is right after the start, with its indent.
        assert!(patched.contains("    wasm.__wbindgen_start();\n    a = __tsrs_value_a();\n"));
    }

    #[test]
    fn a_loader_without_values_is_not_changed() {
        let plain = "function f() {\n    wasm.__wbindgen_start();\n}\n";
        assert_eq!(patch_loader(plain), plain);
        assert_eq!(
            patch_types("export function f(): void;\n"),
            "export function f(): void;\n"
        );
    }

    #[test]
    fn the_types_get_a_name_with_the_type_of_the_getter() {
        let types = "export function __tsrs_value_a(): number;\nexport function __tsrs_value_s(): string;\n";
        let patched = patch_types(types);
        assert!(patched.ends_with("export let a: number;\nexport let s: string;\n"));
    }
}
