//! Making new strings: `replace`, `repeat` and `padStart`.

use super::Str;

/// JS engines refuse longer strings.
const LONGEST: f64 = (1u32 << 29) as f64;

impl Str {
    /// `s.replace(search, replacement)`: the first match only.
    pub fn replace(&self, search: &Str, replacement: &Str) -> Str {
        let Some(at) = self.find(search, 0) else {
            return self.clone();
        };
        let end = at + search.units().len();
        let mut units = self.units()[..at].to_vec();
        self.expand(replacement, at, end, &mut units);
        units.extend_from_slice(&self.units()[end..]);
        Str::from_units(units)
    }

    /// `s.replaceAll(search, replacement)`
    pub fn replace_all(&self, search: &Str, replacement: &Str) -> Str {
        let length = search.units().len();
        let mut units = Vec::new();
        // How much of the string has been copied.
        let mut done = 0;
        let mut from = 0;
        while let Some(at) = self.find(search, from) {
            units.extend_from_slice(&self.units()[done..at]);
            self.expand(replacement, at, at + length, &mut units);
            done = at + length;
            // An empty text is found before every unit and at the end.
            from = done + usize::from(length == 0);
            if from > self.units().len() {
                break;
            }
        }
        units.extend_from_slice(&self.units()[done..]);
        Str::from_units(units)
    }

    /// Adds the replacement for the match from `at` to `end`. In it, as in JS,
    /// `$$` is `$`, `$&` the match, `` $` `` what is before it and `$'` what is
    /// after it.
    fn expand(&self, replacement: &Str, at: usize, end: usize, out: &mut Vec<u16>) {
        const DOLLAR: u16 = b'$' as u16;
        const AND: u16 = b'&' as u16;
        const BEFORE: u16 = b'`' as u16;
        const AFTER: u16 = b'\'' as u16;
        let units = self.units();
        let mut rest = replacement.units();
        while let Some((&unit, next)) = rest.split_first() {
            rest = next;
            if unit != DOLLAR {
                out.push(unit);
                continue;
            }
            match rest.first() {
                Some(&DOLLAR) => out.push(DOLLAR),
                Some(&AND) => out.extend_from_slice(&units[at..end]),
                Some(&BEFORE) => out.extend_from_slice(&units[..at]),
                Some(&AFTER) => out.extend_from_slice(&units[end..]),
                // Any other `$` stands for itself.
                _ => {
                    out.push(DOLLAR);
                    continue;
                }
            }
            rest = &rest[1..];
        }
    }

    /// `s.repeat(count)`
    #[track_caller]
    pub fn repeat(&self, count: impl Into<f64>) -> Str {
        let count = count.into();
        // `NaN` counts as 0, and a fraction is dropped.
        let times = if count.is_nan() { 0.0 } else { count.trunc() };
        if times < 0.0 || times.is_infinite() {
            panic!("cannot repeat a string {count} times");
        }
        if times * self.units().len() as f64 > LONGEST {
            panic!("the string would be too long");
        }
        if self.units().is_empty() {
            return self.clone();
        }
        Str::from_units(self.units().repeat(times as usize))
    }

    /// `s.padStart(length)`
    #[track_caller]
    pub fn pad_start(&self, length: impl Into<f64>) -> Str {
        self.pad_start_with(length, &Str::new(" "))
    }

    /// `s.padStart(length, fill)`
    #[track_caller]
    pub fn pad_start_with(&self, length: impl Into<f64>, fill: &Str) -> Str {
        let padding = self.padding(length.into(), fill);
        Str::concat(&[&padding, self])
    }

    /// `s.padEnd(length)`
    #[track_caller]
    pub fn pad_end(&self, length: impl Into<f64>) -> Str {
        self.pad_end_with(length, &Str::new(" "))
    }

    /// `s.padEnd(length, fill)`
    #[track_caller]
    pub fn pad_end_with(&self, length: impl Into<f64>, fill: &Str) -> Str {
        let padding = self.padding(length.into(), fill);
        Str::concat(&[self, &padding])
    }

    /// `fill`, repeated and cut to what is missing from `length`.
    #[track_caller]
    fn padding(&self, length: f64, fill: &Str) -> Str {
        // `NaN` is not greater than anything, so it adds nothing.
        let missing = length.trunc() - self.units().len() as f64;
        if missing.is_nan() || missing <= 0.0 || fill.units().is_empty() {
            return Str::from_units(Vec::new());
        }
        if length > LONGEST {
            panic!("the string would be too long");
        }
        let units = fill.units().iter().cycle().take(missing as usize);
        Str::from_units(units.copied().collect())
    }
}
