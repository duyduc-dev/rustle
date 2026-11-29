// `i32` behavior. Where nothing stops the program, results must equal plain JS.

// ----- Arithmetic -----

export function arithmetic(a: i32, b: i32): i32 {
  return a * 3 + b - 2 * a + (a % 10);
}

export function division(a: i32, b: i32): number {
  // As in TS, dividing gives a `number`.
  return a / b;
}

export function remainder(a: i32, b: i32): i32 {
  let x: i32 = a;
  x %= b;
  return x + (a % b);
}

export function compound(a: i32): i32 {
  let x: i32 = a;
  x += 5;
  x -= 2;
  x *= 3;
  x %= 1000;
  x++;
  x--;
  --x;
  return x;
}

export function divideByNegativeZero(a: i32): number {
  // The sign of this `-0` matters: the result is `-Infinity` for positive `a`.
  return a / -0;
}

export function extremes(): number {
  const min: i32 = -2147483648;
  const max: i32 = 2147483647;
  return min + 0.5 + (max - 1);
}

export function negation(a: i32): i32 {
  return -(-(-a));
}

// ----- Mixing with number -----

export function widening(a: i32, b: number): number {
  let total: number = a;
  total += a;
  total = total * b + a * b;
  return half(a) + total;
}

function half(x: number): number {
  return x / 2;
}

export function comparisons(a: i32, b: number): boolean {
  return a < b && a !== b + 1 && 0 <= a && a < 2 + 3;
}

export function literalTypes(a: i32): number {
  // `0.5` and `3000000000` cannot be `i32`, so these are `number` operations.
  return a + 0.5 + (a + 3000000000);
}

export function convert(x: number): i32 {
  return toI32(x);
}

export function convertInteger(a: i32): i32 {
  return toI32(a) + toI32(a / 2);
}

// ----- Loops, calls, names -----

export function sumRemainders(n: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) {
    total += i % 7;
  }
  return total;
}

export function collatzSteps(start: i32): i32 {
  let n: i32 = start;
  let steps: i32 = 0;
  while (n !== 1) {
    if (n % 2 === 0) {
      n = toI32(n / 2);
    } else {
      n = 3 * n + 1;
    }
    steps++;
  }
  return steps;
}

export function fibI32(n: i32): i32 {
  if (n < 2) {
    return n;
  }
  return fibI32(n - 1) + fibI32(n - 2);
}

export function match(type: i32, flag: boolean): i32 {
  if (flag) {
    return type + 1;
  }
  return type;
}

// A parameter with the same name as its function.
export function twice(twice: i32): i32 {
  return twice * 2;
}

export function reassigned(n: i32): i32 {
  n += 1;
  return n;
}

export function noResult(n: i32): void {
  reassigned(n);
}

// ----- Must stop with an error -----

export function add(a: i32, b: i32): i32 {
  return a + b;
}

export function subtract(a: i32, b: i32): i32 {
  return a - b;
}

export function multiply(a: i32, b: i32): i32 {
  return a * b;
}

export function negate(a: i32): i32 {
  return -a;
}

export function modulo(a: i32, b: i32): i32 {
  return a % b;
}

// `rustc` can see that these two will fail. The build must still succeed.
export function constantOverflow(): i32 {
  const max: i32 = 2147483647;
  return max + 1;
}

export function constantModuloZero(n: i32): i32 {
  return n % 0;
}

export function countPastMaximum(start: i32): i32 {
  let last: i32 = 0;
  for (let i: i32 = start; i > 0; i++) {
    last = i;
  }
  return last;
}
