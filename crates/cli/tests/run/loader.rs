//! Names the JS loader uses.

use super::run;
use std::path::Path;
use std::process::Command;

/// Every name the JS loader declares must be refused as an export name. This
/// notices when a new wasm-bindgen version adds one.
#[test]
#[ignore = "needs wasm-pack and Node: cargo test -- --ignored"]
fn loader_names_cannot_be_exported() {
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("loader");
    std::fs::create_dir_all(&work_dir).unwrap();
    // Strings in and out make the loader declare many helpers. A listener in a
    // page needs some more.
    let programs = [
        (
            "loader",
            "export function f(s: string): string { return s; }\n",
        ),
        // Values that may be empty are passed another way.
        (
            "empty",
            "export function f(s?: string, n: number | null = 1): boolean | null { return null; }\n\
             export function g(s: string | null): string | undefined { return undefined; }\n",
        ),
        (
            "arrays",
            "export function f(n: number[], i: i32[], b: boolean[], s: string[]): string[] {\n\
             n.push(0); i.push(0); b.push(true); return s.slice();\n}\n",
        ),
        (
            "page",
            "export function f(s: string): string {\n\
             const e: HTMLElement = document.createElement(s);\n\
             e.addEventListener(\"click\", (): void => {});\n\
             e.addEventListener(\"keydown\", (k: KeyboardEvent): void => { f(k.key); });\n\
             const i: HTMLInputElement = document.createElement(\"input\");\n\
             i.checked = !i.checked;\n\
             i.value += e.getAttribute(s) ?? \"\";\n\
             i.remove();\n\
             return e.textContent;\n}\n",
        ),
    ];
    for (name, source) in programs {
        std::fs::write(work_dir.join(format!("{name}.ts")), source).unwrap();
        run(Command::new(env!("CARGO_BIN_EXE_tsrs"))
            .arg("build")
            .arg(format!("{name}.ts"))
            .current_dir(&work_dir));
        let loader = work_dir.join(format!("build/{name}/pkg/{name}.js"));
        check_loader_names(&std::fs::read_to_string(loader).unwrap());
    }
}

fn check_loader_names(loader: &str) {
    let mut checked = 0;
    for line in loader.lines() {
        // Top-level declarations are the ones that start in the first column.
        let line = line.strip_prefix("async ").unwrap_or(line);
        let Some((keyword, rest)) = line.split_once(' ') else {
            continue;
        };
        if !["function", "let", "const", "var", "class"].contains(&keyword) {
            continue;
        }
        let names = rest.split(['(', '=', ';']).next().unwrap();
        for name in names.split(',').map(str::trim) {
            // tsrs already refuses every name starting with `__`.
            if name.starts_with("__") {
                continue;
            }
            let source = format!("export function {name}(): void {{}}");
            assert!(
                tsrs_frontend::parse("t.ts", &source).is_err(),
                "the loader declares `{name}`: add it to RESERVED_EXPORTS"
            );
            checked += 1;
        }
    }
    assert!(checked > 10, "found only {checked} declarations");
}
