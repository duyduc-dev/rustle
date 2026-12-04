// `A & B`: an object that has the properties of both.

interface Named {
  name: string;
}

interface Aged {
  age: number;
  nick?: string;
}

type Person = Named & Aged;

interface Stamp {
  at: number;
}

function describe(p: Person): string {
  return `${p.name} ${p.age} ${p.nick ?? "-"}`;
}

function stamped(p: Named & Stamp & { tag: string }): string {
  return `${p.name}@${p.at}#${p.tag}`;
}

export function people(n: number): string {
  const p: Person = { name: "ann", age: n };
  const q: Person = { name: "bob", age: n + 1, nick: "b" };
  p.age += 1;
  return `${describe(p)}|${describe(q)}`;
}

export function inline(n: number): string {
  return stamped({ name: "x", at: n, tag: "t" });
}

export function lists(n: number): number {
  const all: (Named & Aged)[] = [];
  for (let i = 0; i < n; i++) all.push({ name: `n${i}`, age: i });
  return all.reduce((t, p) => t + p.age + p.name.length, 0);
}

export function same(n: number): number {
  const a: Person = { name: "a", age: n };
  const b: Aged & Named = a;
  b.age = 9;
  return a.age;
}
