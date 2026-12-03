//! The files of what passes to JavaScript, `__js`.

pub const JS: &[(&str, &str)] = &[
    (
        "__js/arrays.rs",
        include_str!("../../../../rt-js/src/js/arrays.rs"),
    ),
    (
        "__js/items.rs",
        include_str!("../../../../rt-js/src/js/items.rs"),
    ),
    (
        "__js/mod.rs",
        include_str!("../../../../rt-js/src/js/mod.rs"),
    ),
    (
        "__js/date.rs",
        include_str!("../../../../rt-js/src/js/date.rs"),
    ),
    (
        "__js/regexp.rs",
        include_str!("../../../../rt-js/src/js/regexp.rs"),
    ),
    (
        "__js/strings.rs",
        include_str!("../../../../rt-js/src/js/strings.rs"),
    ),
];
