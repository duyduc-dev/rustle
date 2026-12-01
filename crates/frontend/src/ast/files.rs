//! The files of a program, and which of them a line belongs to.
//!
//! Lines are numbered through all the files: the first line of the second file
//! comes after the last line of the first. A line number alone then names a
//! place, so a program of many files needs no more in each `Pos` than a program
//! of one.

/// One file of a program.
#[derive(Debug, Clone)]
pub struct SourceFile {
    /// Where it is, as shown in error messages.
    pub path: String,
    /// Where it is from the folder of the file being built, as shown in the
    /// generated code and when the program stops.
    pub name: String,
    /// How many lines the files before it have.
    pub lines_before: usize,
}

/// The files of a program, in the order their lines are numbered.
#[derive(Debug, Clone)]
pub struct Files {
    files: Vec<SourceFile>,
    /// The file being built.
    entry: usize,
}

impl Files {
    /// `files` must not be empty, and must be in the order of `lines_before`.
    pub fn new(files: Vec<SourceFile>, entry: usize) -> Files {
        Files { files, entry }
    }

    pub fn entry(&self) -> &SourceFile {
        &self.files[self.entry]
    }

    pub fn all(&self) -> &[SourceFile] {
        &self.files
    }

    /// The file a line is in, and its number within that file.
    pub fn place(&self, line: usize) -> (&SourceFile, usize) {
        // The files that start before this line. The last of them has it.
        let after = self.files.partition_point(|file| file.lines_before < line);
        let file = &self.files[after.saturating_sub(1)];
        (file, line - file.lines_before)
    }
}
