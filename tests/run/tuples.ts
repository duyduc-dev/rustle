// Tuples: `[number, string]`, a fixed list of items of different types.

interface Point {
  x: number;
  y: number;
}

function minMax(values: number[]): [number, number] {
  let low = values.at(0) ?? 0;
  let high = low;
  for (const value of values) {
    if (value < low) {
      low = value;
    }
    if (value > high) {
      high = value;
    }
  }
  return [low, high];
}

export function range(a: number, b: number, c: number): number {
  const [low, high] = minMax([a, b, c]);
  return high - low;
}

export function items(): string {
  const p: [number, string] = [1, "a"];
  return p[1] + p[0];
}

// A tuple is a reference, as in JS: a second name sees the change.
export function aliasing(): string {
  const p: [number, string] = [1, "a"];
  const q = p;
  q[0] = 5;
  p[1] += "b";
  return p[0] + ":" + q[1];
}

export function listOfPairs(): number {
  const pairs: [string, number][] = [["a", 1], ["b", 2]];
  pairs.push(["c", 3]);
  let total = 0;
  let names = "";
  for (const [name, value] of pairs) {
    names += name;
    total += value;
  }
  return total + names.length;
}

export function byName(): string {
  const scores = new Map<string, [number, number]>();
  scores.set("x", [1, 2]);
  const pair = scores.get("x");
  if (pair === undefined) {
    return "none";
  }
  pair[1] = 9;
  return "x=" + (scores.get("x") ?? [0, 0])[1];
}

function swap([a, b]: [number, string]): [string, number] {
  return [b, a];
}

export function swapped(n: number): string {
  const s = swap([n, "k"]);
  return s[0] + s[1];
}

export function triple(): number {
  const t: [number, boolean, Point] = [1, true, { x: 2, y: 3 }];
  return t[0] + (t[1] ? t[2].x : 0) + t[2].y;
}

export function nullable(flag: boolean): string {
  const maybe: [number, number] | null = flag ? [1, 2] : null;
  if (maybe === null) {
    return "null";
  }
  return "" + (maybe[0] + maybe[1]);
}

export function shown(): string {
  const p: [number, string, boolean] = [1, "a", true];
  console.log(p);
  return "done";
}
