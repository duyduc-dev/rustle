//! The names at the top level, as each file sees them.
//!
//! A file sees what it declares and what it imports. A name it imports may be
//! written differently from the name in the program (`import { a as b }`).

use crate::ast::TypeKind;
use crate::diagnostic::LineIndex;
use crate::lower::{BUILTINS, GlobalName, Lowerer};
use std::collections::{HashMap, HashSet};

/// What one file knows about the names at the top level. The maps are from the
/// name written in the file to the name in the program.
pub(crate) struct FileScope {
    pub(crate) positions: LineIndex,
    /// The file, as messages name it.
    pub(crate) name: String,
    /// What the file declares: the name written, then the name in the program.
    pub(crate) own: HashMap<String, String>,
    /// Functions, variables, and classes where they are used as values.
    pub(crate) values: HashMap<String, String>,
    /// Interfaces, classes and `type` names.
    pub(crate) types: HashMap<String, String>,
    /// The object types written inline: by where the literal starts, the name in
    /// the program.
    pub(crate) inline: HashMap<u32, String>,
    /// What other files can import, as values and as types.
    pub(crate) exported_values: HashSet<String>,
    pub(crate) exported_types: HashSet<String>,
    /// The name written for `export default`, if the file has one.
    pub(crate) default_export: Option<String>,
    /// Classes imported with `import type`.
    pub(crate) type_only: HashSet<String>,
}

impl FileScope {
    pub(crate) fn new(positions: LineIndex, name: String) -> FileScope {
        FileScope {
            positions,
            name,
            own: HashMap::new(),
            values: HashMap::new(),
            types: HashMap::new(),
            inline: HashMap::new(),
            exported_values: HashSet::new(),
            exported_types: HashSet::new(),
            default_export: None,
            type_only: HashSet::new(),
        }
    }
}

impl Lowerer {
    /// The file being lowered.
    pub(crate) fn file(&self) -> &FileScope {
        &self.files[self.current]
    }

    pub(crate) fn file_mut(&mut self) -> &mut FileScope {
        &mut self.files[self.current]
    }

    /// Is the file being lowered the one being built?
    pub(crate) fn in_entry(&self) -> bool {
        self.current == self.entry
    }

    /// Takes a name for a declaration of this file, and says what it is called
    /// in the program: as written, unless another file has taken that name.
    pub(crate) fn claim(&mut self, written: &str) -> String {
        // An interface and a function may share a name within a file.
        if let Some(name) = self.file().own.get(written) {
            return name.clone();
        }
        let name = if self.taken.insert(written.to_string()) {
            written.to_string()
        } else {
            let file = self.files[self.current].name.as_str();
            self.renamed.add(written, self.current + 1, file)
        };
        let own = &mut self.file_mut().own;
        own.insert(written.to_string(), name.clone());
        name
    }

    /// The name in the program of what this file declares as `written`.
    pub(crate) fn own_name(&self, written: &str) -> String {
        self.file().own[written].clone()
    }

    /// The function, declared or built in, that `written` means here.
    pub(crate) fn function_named(&self, written: &str) -> Option<String> {
        let name = if BUILTINS.contains(&written) {
            written
        } else {
            self.file().values.get(written)?
        };
        self.function_names.contains(name).then(|| name.to_string())
    }

    /// The variable at the top of a file that `written` means here.
    pub(crate) fn global_named(&self, written: &str) -> Option<(&str, GlobalName)> {
        let name = self.file().values.get(written)?;
        self.globals
            .get(name)
            .map(|global| (name.as_str(), *global))
    }

    /// The name in the program of the type that `written` means here.
    pub(crate) fn type_named(&self, written: &str) -> Option<&str> {
        self.file().types.get(written).map(String::as_str)
    }

    /// The interface or class that `written` means here.
    pub(crate) fn named_object(&self, written: &str) -> Option<(&str, TypeKind)> {
        let name = self.type_named(written)?;
        self.types.get(name).map(|kind| (name, *kind))
    }

    /// Is `written` a function or a variable of the top level here?
    pub(crate) fn has_value(&self, written: &str) -> bool {
        self.function_named(written).is_some() || self.global_named(written).is_some()
    }

    /// Is `written` an interface or a class here?
    pub(crate) fn has_type(&self, written: &str) -> bool {
        self.named_object(written).is_some()
    }
}
