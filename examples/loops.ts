// Numeric loops used by bench/bench.mjs.

// Floating point arithmetic: add, multiply, divide.
export function leibnizPi(terms: number): number {
  let sum: number = 0;
  let sign: number = 1;
  for (let i: number = 0; i < terms; i++) {
    sum += sign / (2 * i + 1);
    sign = -sign;
  }
  return 4 * sum;
}

// Dominated by `%` on whole numbers.
export function sumRemainders(n: number): number {
  let total: number = 0;
  for (let i: number = 0; i < n; i++) {
    total += i % 7;
  }
  return total;
}

// The same loop with an integer counter.
export function sumRemaindersI32(n: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) {
    total += i % 7;
  }
  return total;
}

// Recursive calls and `i32` arithmetic.
export function fibI32(n: i32): i32 {
  if (n < 2) {
    return n;
  }
  return fibI32(n - 1) + fibI32(n - 2);
}
