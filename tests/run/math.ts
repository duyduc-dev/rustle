// `Math` and `**`. These give the same result as in JS, digit for digit.

export function whole(x: number): string {
  return `${Math.floor(x)} ${Math.ceil(x)} ${Math.round(x)} ${Math.trunc(x)} ${Math.sign(x)} ${Math.abs(x)}`;
}

// `-0` is not visible in text, so it is returned as it is.
export function round(x: number): number {
  return Math.round(x);
}

export function sign(x: number): number {
  return Math.sign(x);
}

export function smallest(a: number, b: number): number {
  return Math.min(a, b);
}

export function largest(a: number, b: number): number {
  return Math.max(a, b);
}

export function several(a: number, b: number, c: number): number {
  return Math.min(a, b, c) * 1000 + Math.max(a, b, c) + Math.min(a) + Math.max(c);
}

export function integers(a: i32, b: i32): i32 {
  const low: i32 = Math.min(a, b, 100);
  const high: i32 = Math.max(a, b, -100);
  const index: i32 = Math.max(0, 5);
  return Math.abs(low) + Math.abs(high % 1000) + Math.min(index) + Math.max(7, 2);
}

export function magnitude(a: i32): i32 {
  return Math.abs(a);
}

export function mixed(i: i32, n: number): number {
  return Math.min(i, n) + Math.max(i, 2.5) + Math.abs(i - n) + Math.floor(i) + Math.sqrt(i * i);
}

export function root(x: number): number {
  return Math.sqrt(x);
}

export function power(a: number, b: number): number {
  return Math.pow(a, b);
}

export function operator(a: number, b: number): number {
  return a ** b;
}

// Two powers are computed without JavaScript. They are returned one at a time,
// so that `-0` shows.
export function squared(x: number): number {
  return x ** 2;
}

export function squaredByName(x: number): number {
  return Math.pow(x, 2);
}

export function halfPower(x: number): number {
  return x ** 0.5;
}

export function halfPowerOfWhole(i: i32): number {
  return Math.pow(i, 0.5) + i ** 2;
}

export function powers(i: i32): number {
  return i ** 2 + 2 ** i + (-i) ** 3 + 2 ** 3 ** 2;
}

export function constants(r: number): number {
  return Math.PI * r ** 2 + Math.E;
}

export function inRange(times: i32): boolean {
  let all: boolean = true;
  for (let i: i32 = 0; i < times; i++) {
    const r: number = Math.random();
    all = all && r >= 0 && r < 1;
  }
  return all;
}

export function index(values: i32): i32 {
  const list: i32[] = [10, 20, 30, 40];
  return list[Math.floor(values / 3)] + list[toI32(Math.min(values, 3))];
}

// The functions below are computed in Rust, and may differ from JS in the last
// digit.

export function sine(x: number): number {
  return Math.sin(x);
}

export function cosine(x: number): number {
  return Math.cos(x);
}

export function tangent(x: number): number {
  return Math.tan(x);
}

export function exponential(x: number): number {
  return Math.exp(x);
}

export function natural(x: number): number {
  return Math.log(x);
}

export function decimal(x: number): number {
  return Math.log10(x);
}

export function angle(y: number, x: number): number {
  return Math.atan2(y, x);
}

export function arcasinOf(x: number): number {
  return Math.asin(x);
}

export function arcacosOf(x: number): number {
  return Math.acos(x);
}

export function arcatanOf(x: number): number {
  return Math.atan(x);
}

export function sinhOf(x: number): number {
  return Math.sinh(x);
}

export function coshOf(x: number): number {
  return Math.cosh(x);
}

export function tanhOf(x: number): number {
  return Math.tanh(x);
}

export function cbrtOf(x: number): number {
  return Math.cbrt(x);
}

export function log2Of(x: number): number {
  return Math.log2(x);
}

export function log1pOf(x: number): number {
  return Math.log1p(x);
}

export function expm1Of(x: number): number {
  return Math.expm1(x);
}

export function distance(x: number, y: number): number {
  return Math.hypot(x, y);
}

export function logConstants(): number {
  return Math.LN2 + Math.LN10 + Math.LOG2E + Math.LOG10E + Math.SQRT2 + Math.SQRT1_2;
}

// Recursion through the math library must stop safely.
export function endless(x: number): number {
  return endless(Math.sin(x) + 1) + Math.cos(x);
}
