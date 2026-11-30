//! Invisible marks that tie lines of the generated text to source lines.

/// Brackets a source line number inside the generated text. These control
/// characters cannot appear otherwise: string literals escape them.
pub(crate) const MARK_START: char = '\u{1}';

pub(crate) const MARK_END: char = '\u{2}';

/// Removes the marks from the finished text, and returns for each one the line of
/// the Rust file it was on, with its source line.
pub(crate) fn take_marks(text: &str) -> (String, Vec<(u32, u32)>) {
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
