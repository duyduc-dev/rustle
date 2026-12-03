// `T extends X`: the body is checked with the real type, so it may use what X has.

interface Named {
  name: string;
}

interface Person {
  name: string;
  age: number;
}

class Dog implements Named {
  name: string;
  constructor(name: string) {
    this.name = name;
  }
}

function nameOf<T extends Named>(x: T): string {
  return x.name;
}

function oldest<T extends Person>(items: T[]): T | null {
  let best: T | null = null;
  for (const item of items) {
    if (best === null || item.age > best.age) {
      best = item;
    }
  }
  return best;
}

function twice<T extends number>(x: T): number {
  return x * 2;
}

function show<T extends number | string>(x: T): string {
  return `<${x}>`;
}

class Util {
  longest<T extends Named>(a: T, b: T): T {
    return a.name.length >= b.name.length ? a : b;
  }
}

export function names(n: string): string {
  const p: Person = { name: n, age: 3 };
  const d = new Dog(n + "!");
  return nameOf(p) + nameOf(d);
}

export function oldestName(a: number, b: number): string {
  const items: Person[] = [
    { name: "x", age: a },
    { name: "y", age: b },
  ];
  const found = oldest(items);
  return found === null ? "none" : found.name;
}

export function numbers(n: number, t: string): string {
  return twice(n) + show(n) + show(t);
}

export function longest(a: string, b: string): string {
  const u = new Util();
  const p: Person = { name: a, age: 1 };
  const q: Person = { name: b, age: 2 };
  return u.longest(p, q).name;
}
