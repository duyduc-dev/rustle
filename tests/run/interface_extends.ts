// `extends` between interfaces: a child is also each of its parents.

interface Named {
  name: string;
}

interface Aged extends Named {
  age: number;
}

interface Person extends Aged {
  greet(): string;
}

class Student implements Person {
  name: string;
  age: number;
  constructor(name: string, age: number) {
    this.name = name;
    this.age = age;
  }
  greet(): string {
    return "hi " + this.name;
  }
}

// Two interfaces with one parent, and one that extends both.
interface Base {
  id: number;
}
interface Left extends Base {
  left: number;
}
interface Right extends Base {
  right: number;
}
interface Both extends Left, Right {
  total(): number;
}

class Pair implements Both {
  id: number = 1;
  left: number = 2;
  right: number = 3;
  total(): number {
    return this.id + this.left + this.right;
  }
}

function show(n: Named): string {
  return n.name;
}

function older(a: Aged): number {
  return a.age + 1;
}

function ids(b: Base): number {
  return b.id;
}

export function literals(): string {
  const a: Aged = { name: "ann", age: 30 };
  return show(a) + older(a);
}

export function writes(): string {
  const a: Aged = { name: "ann", age: 30 };
  a.age = 31;
  a.age += 2;
  a.name = a.name + "!";
  return show(a) + a.age;
}

export function classes(): string {
  const p: Person = new Student("bob", 20);
  const parent: Aged = p;
  return p.greet() + " " + show(p) + " " + older(parent) + " " + show(parent);
}

export function diamond(): number {
  const both: Both = new Pair();
  const l: Left = both;
  const r: Right = both;
  return ids(both) + ids(l) + ids(r) + both.total() + l.left + r.right;
}

export function arrays(): string {
  const people: Aged[] = [new Student("c", 1), { name: "d", age: 2 }];
  let out = "";
  for (const p of people) {
    out += show(p) + older(p);
  }
  return out;
}

export function nullable(): string {
  let n: Named | null = null;
  const before = n === null ? "none" : "some";
  n = { name: "e" };
  return before + (n !== null ? n.name : "");
}
