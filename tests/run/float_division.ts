// Zero divided by zero is NaN, also when the result is used further.
//
// LLVM 23 gets these wrong without a workaround in the generated code:
// https://github.com/llvm/llvm-project/issues/246503

export function literalTimes(x: i32): number {
  return 0.5 * (0 / x);
}

export function compoundTimes(x: i32): number {
  let v: number = 0.5;
  v *= 0 / x;
  return v;
}

export function zeroFromVariable(x: i32): number {
  const zero: number = 0;
  return (zero / x) * x;
}

export function zeroFromInteger(x: i32): number {
  const zero: i32 = 0;
  return 3 * (zero / x);
}

export function divisorFromLoop(n: i32): number {
  let divisor: number = 853.5;
  for (let i: i32 = 0; i < n; i++) {
    divisor = 0;
  }
  return 0 * (0 / divisor);
}

export function divideAssign(x: i32): number {
  let v: number = 0;
  v /= x;
  return v * 2;
}

export function thenConverted(x: i32): i32 {
  let v: number = 0.5;
  v *= 0 / (x + x);
  // Must stop for x = 0, because `v` is NaN.
  return toI32(v);
}

export function numberDivisor(x: number): number {
  return 2 * (0 / x);
}

export function ordinary(a: number, b: number): number {
  return a / b + 1 / b + a / 4;
}
