//! Declarations whose name in the program is not the one written, because
//! another file declares that name too.

use crate::diagnostic::Diagnostic;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct Renamed {
    /// By the name in the program: the name written, and the file's name.
    names: HashMap<String, (String, String)>,
}

impl Renamed {
    /// Makes up the name in the program for what file number `number`, called
    /// `file`, declares as `written`.
    pub(crate) fn add(&mut self, written: &str, number: usize, file: &str) -> String {
        // Source names cannot start with `__`, so this clashes with nothing.
        let name = format!("__m{number}_{written}");
        let was = (written.to_string(), file.to_string());
        self.names.insert(name.clone(), was);
        name
    }

    /// Records the made-up name of a `static` member, written `Class.member`.
    pub(crate) fn add_member(&mut self, name: String, written: String, file: String) {
        self.names.insert(name, (written, file));
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// The name as written in the source.
    // `'a` ties the answer to both inputs: it borrows from one of them.
    pub fn written<'a>(&'a self, name: &'a str) -> &'a str {
        self.names.get(name).map_or(name, |(written, _)| written)
    }

    /// Puts the names as written into an error. Where it speaks of two
    /// declarations of one name, a renamed one says its file, as TypeScript
    /// does.
    pub fn restore(&self, error: &mut Diagnostic) {
        if self.is_empty() {
            return;
        }
        let help = error.help.as_deref().unwrap_or("");
        let twice = self.meant_twice(&[&error.message, help]);
        error.message = self.restored(&error.message, &twice);
        if let Some(help) = &error.help {
            error.help = Some(self.restored(help, &twice));
        }
    }

    /// The written names that stand for more than one declaration in `texts`.
    fn meant_twice(&self, texts: &[&str]) -> HashSet<String> {
        let mut meant: HashMap<&str, HashSet<&str>> = HashMap::new();
        for text in texts {
            // Between backticks a message quotes source.
            let mut quoted = false;
            for (word, after) in words(text) {
                match self.names.get(word) {
                    Some((written, _)) => {
                        meant.entry(written).or_default().insert(word);
                    }
                    None if quoted => {
                        meant.entry(word).or_default().insert(word);
                    }
                    None => {}
                }
                quoted ^= after == "`";
            }
        }
        meant
            .into_iter()
            .filter(|(_, declarations)| declarations.len() > 1)
            .map(|(written, _)| written.to_string())
            .collect()
    }

    fn restored(&self, text: &str, twice: &HashSet<String>) -> String {
        words(text)
            .map(|(word, after)| match self.names.get(word) {
                Some((written, file)) if twice.contains(written) => {
                    format!("import(\"{file}\").{written}{after}")
                }
                Some((written, _)) => format!("{written}{after}"),
                None => format!("{word}{after}"),
            })
            .collect()
    }
}

/// Each word of a text, perhaps empty, with the one character after it that is
/// no part of a word, if there is one.
fn words(text: &str) -> impl Iterator<Item = (&str, &str)> {
    let outside = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
    text.split_inclusive(outside).map(move |piece| {
        let word = piece.trim_end_matches(outside);
        (word, &piece[word.len()..])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Pos;

    fn restored(message: &str) -> String {
        let mut renamed = Renamed::default();
        assert_eq!(renamed.add("Item", 2, "b.ts"), "__m2_Item");
        renamed.add("value", 3, "c.ts");
        let pos = Pos { line: 1, column: 1 };
        let mut error = Diagnostic::new("a.ts", pos, message);
        renamed.restore(&mut error);
        error.message
    }

    #[test]
    fn writes_names_as_they_are_in_the_source() {
        assert_eq!(restored("`__m2_Item[]` has no `x`"), "`Item[]` has no `x`");
        // The word outside backticks is only a word.
        assert_eq!(
            restored("return value: `__m3_value`"),
            "return value: `value`"
        );
        assert_eq!(restored("nothing — é `x`"), "nothing — é `x`");
    }

    #[test]
    fn tells_two_declarations_apart() {
        assert_eq!(
            restored("expected `Item`, found `__m2_Item | null`"),
            "expected `Item`, found `import(\"b.ts\").Item | null`"
        );
    }
}
