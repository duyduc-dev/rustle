//! The files of the strings for JavaScript, `__js`.

pub const JS: &[(&str, &str)] = &[
    (
        "__js/mod.rs",
        include_str!("../../../../rt-js/src/js/mod.rs"),
    ),
    (
        "__js/strings.rs",
        include_str!("../../../../rt-js/src/js/strings.rs"),
    ),
];
