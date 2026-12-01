//! Reading the source files, and remembering what they held, so that `watch`
//! can tell when one changes.

use std::fs;

use tsrs_frontend::Found;

/// The files a build has asked for. `None` stands for a file that could not be
/// read.
#[derive(Default)]
pub struct Sources {
    seen: Vec<(String, Option<String>)>,
}

impl Sources {
    pub fn read(&mut self, path: &str) -> Result<Found, String> {
        let text = fs::read_to_string(path);
        if !self.seen.iter().any(|(known, _)| known == path) {
            let seen = text.as_ref().ok().cloned();
            self.seen.push((path.to_string(), seen));
        }
        let text = text.map_err(|error| error.to_string())?;
        // The same file reached by two paths, such as through a link, is one.
        let id = fs::canonicalize(path)
            .map_or(path.to_string(), |real| real.to_string_lossy().into_owned());
        Ok(Found { id, text })
    }

    /// What each of those files holds now.
    pub fn now(&self) -> Vec<Option<String>> {
        self.seen
            .iter()
            .map(|(path, _)| fs::read_to_string(path).ok())
            .collect()
    }

    /// Is this what each of them held when first read?
    pub fn unchanged(&self, now: &[Option<String>]) -> bool {
        self.seen.iter().map(|(_, text)| text).eq(now)
    }
}
