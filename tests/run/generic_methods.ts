// Methods with type parameters of their own: a copy of the method for each set of
// types that a call works out, as for generic functions.

class Box<T> {
  value: T;
  constructor(value: T) {
    this.value = value;
  }
  map<U>(f: (x: T) => U): Box<U> {
    return new Box<U>(f(this.value));
  }
  pair<U>(other: U): [T, U] {
    return [this.value, other];
  }
  get(): T {
    return this.value;
  }
  replace<U>(other: U): Box<U> {
    return this.map((x: T): U => other);
  }
}

class List<T> {
  items: T[] = [];
  add(item: T): void {
    this.items.push(item);
  }
  mapAll<U>(f: (x: T) => U): List<U> {
    const out = new List<U>();
    for (const item of this.items) {
      out.add(f(item));
    }
    return out;
  }
  fold<A>(start: A, f: (acc: A, x: T) => A): A {
    let acc = start;
    for (const item of this.items) {
      acc = f(acc, item);
    }
    return acc;
  }
}

class Util {
  calls: number = 0;
  same<A>(x: A): A {
    this.calls += 1;
    return x;
  }
  first<A>(items: A[]): A | null {
    return items.length > 0 ? items[0] : null;
  }
  twice<A>(x: A): A[] {
    return [this.same(x), this.same(x)];
  }
  make<U>(): U[] {
    return [];
  }
  private secret<A>(x: A): A {
    return x;
  }
  reveal(n: number): number {
    return this.secret(n) + 1;
  }
}

export function explicit(n: number): string {
  const u = new Util();
  const none = u.make<string>();
  const nums = u.make<number>();
  nums.push(n);
  const b = new Box(n).map<string>((x: number): string => "e" + x);
  return none.length + b.get() + nums.length + u.same<number>(n);
}

export function mapped(n: number): string {
  const b = new Box(n);
  const s = b.map((x: number): string => "n" + x);
  const l = s.map((x: string): number => x.length);
  return s.get() + l.get();
}

export function pairs(n: number, t: string): string {
  const b = new Box(n);
  const p = b.pair(t);
  const q = b.pair(true);
  return p[0] + p[1] + q[1];
}

export function replaced(n: number): string {
  const b = new Box(n).replace("x").replace(7);
  return "" + b.get();
}

export function lists(n: number): string {
  const l = new List<number>();
  l.add(n);
  l.add(n + 1);
  const words = l.mapAll((x: number): string => "w" + x);
  const total = l.fold(0, (acc: number, x: number): number => acc + x);
  const joined = words.fold("", (acc: string, x: string): string => acc + x);
  return total + joined;
}

export function util(n: number, t: string): string {
  const u = new Util();
  const a = u.same(n);
  const b = u.same(t);
  const c = u.first([1, 2, 3]);
  const d = u.first(["z"]);
  const e = u.first([] as number[]);
  const f = u.twice(t);
  return a + b + (c ?? -1) + (d ?? "") + (e === null ? "-" : "+") + f.length + u.calls + u.reveal(n);
}
