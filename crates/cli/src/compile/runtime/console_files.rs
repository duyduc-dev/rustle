//! The files of the console runtime, `__console`.

pub const CONSOLE: &[(&str, &str)] = &[
    (
        "__console/collections.rs",
        include_str!("../../../../rt-console/src/console/collections.rs"),
    ),
    (
        "__console/method.rs",
        include_str!("../../../../rt-console/src/console/method.rs"),
    ),
    (
        "__console/copier.rs",
        include_str!("../../../../rt-console/src/console/copier.rs"),
    ),
    (
        "__console/call.rs",
        include_str!("../../../../rt-console/src/console/call.rs"),
    ),
    (
        "__console/mod.rs",
        include_str!("../../../../rt-console/src/console/mod.rs"),
    ),
    (
        "__console/objects.rs",
        include_str!("../../../../rt-console/src/console/objects.rs"),
    ),
    (
        "__console/shim.rs",
        include_str!("../../../../rt-console/src/console/shim.rs"),
    ),
    (
        "__console/values.rs",
        include_str!("../../../../rt-console/src/console/values.rs"),
    ),
];
