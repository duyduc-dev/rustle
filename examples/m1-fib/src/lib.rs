// Brings `#[wasm_bindgen]` into scope.
use wasm_bindgen::prelude::*;

/// Naive recursive Fibonacci. It is slow on purpose: pure CPU work,
/// which makes it a useful benchmark later (M2).
#[wasm_bindgen]
pub fn fib(n: f64) -> f64 {
    if n < 2.0 {
        return n;
    }
    // No `return` and no semicolon: the last expression is the return value.
    fib(n - 1.0) + fib(n - 2.0)
}

// Compiled only for `cargo test`. These tests run natively, not in Wasm.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_cases() {
        assert_eq!(fib(0.0), 0.0);
        assert_eq!(fib(1.0), 1.0);
    }

    #[test]
    fn fib_of_30() {
        assert_eq!(fib(30.0), 832_040.0);
    }
}
