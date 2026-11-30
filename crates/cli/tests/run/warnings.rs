//! The runtime libraries must not make `rustc` warn in a program's build.

use std::process::Command;

#[test]
#[ignore = "needs wasm-pack: cargo test -- --ignored"]
fn the_libraries_build_without_warnings() {
    let work_dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("warnings");
    std::fs::create_dir_all(&work_dir).unwrap();
    // Each program uses very little of a library, which is when unused parts
    // would be reported.
    let programs = [
        (
            "small",
            "export function f(s: string): string { return s; }\n",
        ),
        (
            "page",
            "export function f(): void { document.createElement(\"p\"); }\n",
        ),
    ];
    for (name, source) in programs {
        std::fs::write(work_dir.join(format!("{name}.ts")), source).unwrap();
        // The crate is built again, so that its warnings are printed again.
        let _ = std::fs::remove_dir_all(work_dir.join("build"));
        let output = Command::new(env!("CARGO_BIN_EXE_tsrs"))
            .arg("build")
            .arg(format!("{name}.ts"))
            .current_dir(&work_dir)
            .output()
            .expect("cannot start tsrs");
        let messages = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{messages}");
        assert!(!messages.contains("warning:"), "{name}: {messages}");
    }
}
