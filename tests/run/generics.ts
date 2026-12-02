// Generic functions: `function first<T>(items: T[]): T`. Each set of type
// arguments gets its own copy of the function.

interface Point {
  x: number;
  y: number;
}

function first<T>(items: T[]): T {
  return items[0];
}

function identity<T>(value: T): T {
  return value;
}

function pair<A, B>(a: A, b: B): [A, B] {
  return [a, b];
}

function lastOr<T>(items: T[], fallback: T): T {
  return items.length > 0 ? items[items.length - 1] : fallback;
}

function mapItems<T, U>(items: T[], convert: (item: T) => U): U[] {
  const out: U[] = [];
  for (const item of items) {
    out.push(convert(item));
  }
  return out;
}

function count<T>(items: T[], at: i32): i32 {
  if (at >= items.length) {
    return 0;
  }
  return 1 + count(items, at + 1);
}

function twice<T>(value: T): [T, T] {
  return pair(value, value);
}

function filled<T>(size: i32, value: T): T[] {
  const out: T[] = [];
  for (let i = 0; i < size; i++) {
    out.push(value);
  }
  return out;
}

export function numbers(): number {
  return first([4, 5]) + identity<number>(2) + lastOr([1, 2, 3], 0);
}

export function strings(): string {
  return first(["a", "b"]) + identity("z") + lastOr([], "none");
}

export function objects(): number {
  const points: Point[] = [{ x: 1, y: 2 }, { x: 3, y: 4 }];
  const p = first(points);
  p.x = 10;
  return first(points).x + lastOr(points, p).y;
}

export function pairs(): string {
  const p = pair(1, "a");
  const q = pair(true, [1, 2]);
  return p[1] + p[0] + q[0] + q[1].length;
}

export function mapped(): string {
  const lengths = mapItems(["a", "bb", "ccc"], (s: string): number => s.length);
  const labels = mapItems([1, 2, 3], (n: number): string => "n" + n);
  return lengths.join("+") + "|" + labels.join(",");
}

export function recursive(): number {
  return count([1, 2, 3], 0) + count(["a"], 0);
}

export function nested(): string {
  const t = twice("ab");
  const u = twice(7);
  return t[0] + t[1] + u[0] + u[1];
}

export function made(n: i32): number {
  return filled(n, 2.5).length + filled(n, "x").join("").length;
}

export function whole(): number {
  const items: i32[] = [7, 8];
  return first(items) + identity(5);
}
