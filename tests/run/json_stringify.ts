// JSON.stringify: the text must be the same as JavaScript's.

interface Point {
  x: number;
  y: number;
}

interface Labeled {
  label: string;
  note?: string;
  point: Point;
}

class User {
  name: string;
  age: number;
  tags: string[] = [];
  private secret: string = "s";
  constructor(name: string, age: number) {
    this.name = name;
    this.age = age;
  }
}

class Loud {
  word: string = "hi";
  get shout(): string {
    return this.word.toUpperCase();
  }
}

class Admin extends User {
  level: number = 3;
}

interface Circle {
  kind: "circle";
  r: number;
}

interface Square {
  kind: "square";
  side: number;
}

type Shape = Circle | Square;

export function scalars(): string {
  const nan: number = 0 / 0;
  const big: number = 1 / 0;
  const zero: number = -0;
  return [
    JSON.stringify(1),
    JSON.stringify(-1.5),
    JSON.stringify(zero),
    JSON.stringify(nan),
    JSON.stringify(big),
    JSON.stringify(1e21),
    JSON.stringify(true),
    JSON.stringify("a\"b\\c\nd\té\u0001 \u{1F600}"),
    JSON.stringify(""),
  ].join("|");
}

export function nulls(): string {
  const n: number | null = null;
  const s: string | null = "x";
  return JSON.stringify(n) + JSON.stringify(s);
}

export function arrays(): string {
  const nested: number[][] = [[1, 2], [], [3]];
  const empty: string[] = [];
  const words: string[] = ["a", "b"];
  return JSON.stringify(nested) + JSON.stringify(empty) + JSON.stringify(words);
}

export function objects(): string {
  const p: Point = { x: 1, y: 2.5 };
  const l: Labeled = { label: "l", point: p };
  const m: Labeled = { label: "m", note: "n", point: { x: 0, y: -1 } };
  return JSON.stringify(p) + JSON.stringify(l) + JSON.stringify(m);
}

export function classes(): string {
  const u = new User("ann", 30);
  u.tags.push("a");
  u.tags.push("b");
  const a = new Admin("bob", 40);
  return JSON.stringify(u) + JSON.stringify(a) + JSON.stringify(new Loud());
}

export function collections(): string {
  const map = new Map<string, number>();
  map.set("a", 1);
  const set = new Set<number>();
  set.add(1);
  const rec: Record<string, number> = { b: 2, a: 1 };
  const pair: [number, string] = [1, "x"];
  return JSON.stringify(map) + JSON.stringify(set) + JSON.stringify(rec) + JSON.stringify(pair);
}

export function unions(): string {
  const shapes: Shape[] = [
    { kind: "circle", r: 1 },
    { kind: "square", side: 2 },
  ];
  const either: number | string = 5;
  return JSON.stringify(shapes) + JSON.stringify(either);
}

export function indented(): string {
  const l: Labeled = { label: "l", note: "n", point: { x: 1, y: 2 } };
  const list: number[] = [1, 2];
  const empty: number[] = [];
  return (
    JSON.stringify(l, null, 2) +
    "|" +
    JSON.stringify(list, null, 4) +
    "|" +
    JSON.stringify(empty, null, 2) +
    "|" +
    JSON.stringify(l, null, 0)
  );
}

export function roundTrip(n: number, s: string): string {
  const p: Point = { x: n, y: n * 2 };
  return JSON.stringify(p) + JSON.stringify(s) + JSON.stringify([n, s.length]);
}
