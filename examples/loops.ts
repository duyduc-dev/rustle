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
