// `new Box(1)` without the types: they come from the arguments, or from the type
// that is wanted, as in TypeScript.

class Box<T> {
  value: T;
  constructor(value: T) {
    this.value = value;
  }
  get(): T {
    return this.value;
  }
}

class Pair<A, B> {
  first: A;
  second: B;
  constructor(first: A, second: B) {
    this.first = first;
    this.second = second;
  }
  swap(): Pair<B, A> {
    return new Pair(this.second, this.first);
  }
}

class Stack<T> {
  items: T[] = [];
  push(item: T): void {
    this.items.push(item);
  }
  size(): number {
    return this.items.length;
  }
}

function wrap<T>(value: T): Box<T> {
  return new Box(value);
}

export function numbers(n: number): number {
  const a = new Box(n);
  const b = new Box(new Box(n + 1));
  return a.get() + b.get().get();
}

export function words(t: string): string {
  const a = new Box(t);
  return a.get() + a.get().length;
}

export function literal(): string {
  const a = new Box(41);
  const b = new Box("x");
  return (a.get() + 1) + b.get();
}

export function pairs(n: number, t: string): string {
  const p = new Pair(n, t);
  const q = p.swap();
  return p.first + p.second + "|" + q.first + q.second;
}

export function wanted(): number {
  const s: Stack<number> = new Stack();
  s.push(1);
  s.push(2);
  const b: Box<number[]> = new Box([]);
  b.get().push(7);
  return s.size() + b.get().length;
}

export function inGeneric(n: number): number {
  return wrap(n).get() + wrap(wrap(n)).get().get();
}

export function sameClass(n: number): number {
  const a = new Box<number>(n);
  const b = new Box(n);
  return a.get() + b.get();
}
