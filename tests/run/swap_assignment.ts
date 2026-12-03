// Destructuring assignment: `[a, b] = [b, a]` and the like.

class Point {
  x: number;
  y: number;
  constructor(x: number, y: number) {
    this.x = x;
    this.y = y;
  }
  flip(): void {
    [this.x, this.y] = [this.y, this.x];
  }
}

export function swap(a: number, b: number): number[] {
  [a, b] = [b, a];
  return [a, b];
}

export function fib(n: i32): number {
  let a = 0;
  let b = 1;
  for (let i: i32 = 0; i < n; i++) {
    [a, b] = [b, a + b];
  }
  return a;
}

export function reverse(xs: number[]): number[] {
  let i: i32 = 0;
  let j: i32 = xs.length - 1;
  while (i < j) {
    [xs[i], xs[j]] = [xs[j], xs[i]];
    i += 1;
    j -= 1;
  }
  return xs;
}

export function flipped(x: number, y: number): number {
  const p = new Point(x, y);
  p.flip();
  return p.x * 100 + p.y;
}

function pair(n: i32): [number, string] {
  return [n * 2, "n" + n];
}

export function fromTuple(n: i32): string {
  let count = 0;
  let label = "";
  [count, label] = pair(n);
  return label + ":" + count;
}

export function fromArray(xs: number[]): number {
  let first = 0;
  let second = 0;
  [first, second] = xs;
  return first - second;
}

export function skipped(xs: number[]): number {
  let last = 0;
  [, , last] = xs;
  return last;
}

export function threeWay(a: string, b: string, c: string): string {
  [a, b, c] = [c, a, b];
  return a + b + c;
}
