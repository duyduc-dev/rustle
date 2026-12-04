// `<T = number>`: what a type written without its types, or with fewer, gets.

class Box<T = number> {
  constructor(public value: T) {}
  get(): T {
    return this.value;
  }
}

interface Pair<A = string, B = number> {
  first: A;
  second: B;
}

type Maybe<T = string> = T | null;

class Stack<T = number> {
  private items: T[] = [];
  push(x: T): void {
    this.items.push(x);
  }
  size(): number {
    return this.items.length;
  }
}

export function bare(n: number): number {
  const b: Box = new Box(n);
  return b.get() + 1;
}

export function named(s: string): string {
  const b: Box<string> = new Box(s);
  return b.get() + "!";
}

export function pairs(n: number): string {
  const p: Pair = { first: "a", second: n };
  const q: Pair<boolean> = { first: n > 0, second: 2 };
  const r: Pair<number, number> = { first: 1, second: 2 };
  return `${p.first}${p.second}${q.first}${q.second}${r.first}${r.second}`;
}

export function maybe(n: number): string {
  const a: Maybe = n > 0 ? "yes" : null;
  const b: Maybe<number> = n > 1 ? n : null;
  return `${a ?? "none"}${b ?? -1}`;
}

export function stack(n: number): number {
  const s: Stack = new Stack();
  for (let i = 0; i < n; i++) s.push(i);
  return s.size();
}
