// `...` in array and object literals.

interface Point {
  x: i32;
  y: i32;
  name: string;
  tags: string[];
}

interface Circle {
  kind: "circle";
  radius: number;
  at: Point;
}

interface Square {
  kind: "square";
  side: number;
}

type Shape = Circle | Square;

function show(list: number[]): string {
  return `${list.length}:${list.join()}`;
}

export function lists(n: i32): string {
  const a: number[] = [1, 2];
  const none: number[] = [];
  const all: number[] = [...a, n, ...a, ...none, 7];
  const copy: number[] = [...a];
  copy.push(9);
  const first: number[] = [...all, ...copy];
  const empty: number[] = [...none];
  // Each part is gone through when it is reached.
  const grown: i32[] = [0];
  const result: i32[] = [...grown, grown.push(n), ...grown, grown.push(n + 1), ...grown];
  return `${show(all)} ${show(a)} ${show(copy)} ${show(first)} ${show(empty)} ${result.join()}`;
}

export function others(text: string): string {
  const words: Set<string> = new Set(text.split(" "));
  const counts: Map<string, i32> = new Map();
  for (const word of text.split(" ")) {
    counts.set(word, (counts.get(word) ?? 0) + 1);
  }
  const unique: string[] = [...words];
  const keys: string[] = [...counts.keys(), "end"];
  const values: i32[] = [0, ...counts.values()];
  const parts: string[] = [...text.split(""), ...unique];
  return `${unique.join("|")} ${keys.join("|")} ${values.join()} ${parts.length}`;
}

function describe(point: Point): string {
  return `${point.x},${point.y},${point.name},${point.tags.join("")}`;
}

let calls: i32 = 0;

function bump(point: Point): i32 {
  calls++;
  point.x += 100;
  point.y += 100;
  return point.x;
}

function make(n: i32): Point {
  calls += 10;
  return { x: n, y: n + 1, name: "made", tags: ["m"] };
}

export function objects(n: i32): string {
  calls = 0;
  const base: Point = { x: n, y: 2, name: "base", tags: ["a"] };
  const same: Point = { ...base };
  const moved: Point = { ...base, x: 50 };
  const renamed: Point = { ...base, name: "new", tags: [...base.tags, "b"] };
  // A copy is another object, which shares what it holds.
  same.x++;
  same.tags.push("s");
  // The properties are read before what follows changes the object.
  const early: Point = { ...base, name: `${bump(base)}` };
  const later: Point = { ...base, ...make(n), y: 0 };
  const two: Point = { ...make(1), ...base };
  return [base, same, moved, renamed, early, later, two].map((p: Point): string => describe(p)).join(" ") + ` ${calls}`;
}

export function unions(radius: number): string {
  const at: Point = { x: 1, y: 2, name: "p", tags: [] };
  const circle: Circle = { kind: "circle", radius: radius, at: at };
  const wider: Circle = { ...circle, radius: radius * 2, at: { ...circle.at, x: 5 } };
  const shapes: Shape[] = [circle, wider, { kind: "square", side: 1 }];
  const more: Shape[] = [...shapes, ...shapes];
  console.log(wider, more.length, [...new Set([1, 2, 1])]);
  let out: string = "";
  for (const shape of more) {
    switch (shape.kind) {
      case "circle":
        out += `c${shape.radius}@${shape.at.x} `;
        break;
      case "square":
        out += `s${shape.side} `;
        break;
    }
  }
  return out;
}

interface Action {
  name: string;
  run: (n: i32) => i32;
}

// Functions written in the literals say which function type they are.
export function functions(n: i32): string {
  const base: Action = { name: "base", run: (v: i32): i32 => v };
  const doubled: Action = { ...base, run: (v: i32): i32 => v * 2 };
  const all: ((v: i32) => i32)[] = [base.run, (v: i32): i32 => v + 1];
  const more: ((v: i32) => i32)[] = [(v: i32): i32 => -v, ...all, doubled.run];
  return more.map((f: (v: i32) => i32): i32 => f(n)).join() + doubled.name;
}

