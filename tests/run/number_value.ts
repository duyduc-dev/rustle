// `Number`, `String` and `Boolean` passed as functions, as `.map(Number)` does.

export function parse(s: string): number[] {
  return s.split(",").map(Number);
}

export function sum(s: string): number {
  return s
    .split(" ")
    .map(Number)
    .reduce((a: number, b: number): number => a + b, 0);
}

export function flags(): number[] {
  return [true, false, true].map(Number);
}

export function again(xs: number[]): number[] {
  return xs.map(Number);
}

export function texts(xs: number[]): string[] {
  return xs.map(String);
}

export function truthy(xs: string[]): boolean[] {
  return xs.map(Boolean);
}

export function kept(xs: string[]): string[] {
  return xs.filter(Boolean);
}
