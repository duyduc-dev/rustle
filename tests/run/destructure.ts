// Taking objects and the pairs of maps apart.

interface Point {
  x: i32;
  y: i32;
  label: string;
}

interface Circle {
  kind: "circle";
  center: Point;
  radius: number;
}

class Box1 {
  width: i32 = 2;
  next: Box1 | null = null;
}

export function declared(a: i32, b: i32): string {
  const point: Point = { x: a, y: b, label: "p" };
  const { x, y: height }: Point = point;
  let { label, x: moved }: Point = point;
  label += "!";
  moved += height;
  point.x = 100;
  // The names keep what they took.
  return `${x} ${height} ${label} ${moved} ${point.x}`;
}

export function nested(a: i32): string {
  const circle: Circle = { kind: "circle", center: { x: a, y: 0, label: "c" }, radius: 1.5 };
  const { center, radius, kind }: Circle = circle;
  const { x, label }: Point = center;
  const first: Box1 = new Box1();
  first.next = new Box1();
  const { width, next }: Box1 = first;
  const found: Box1 = next ?? first;
  return `${kind} ${radius} ${x} ${label} ${width} ${found.width}`;
}

let made: i32 = 0;

function make(): Point {
  made++;
  return { x: made, y: made * 2, label: `${made}` };
}

// The value is worked out once.
export function once(): string {
  made = 0;
  const { x, y, label }: Point = make();
  return `${x} ${y} ${label} ${made}`;
}

export function looped(n: i32): string {
  const points: Point[] = [];
  for (let i: i32 = 0; i < n; i++) {
    points.push({ x: i, y: i * i, label: `l${i}` });
  }
  let out: string = "";
  for (const { x, label } of points) {
    out += `${label}=${x} `;
  }
  const later: (() => i32)[] = [];
  for (let { y, x } of points) {
    y += x;
    later.push((): i32 => y);
  }
  for (const get of later) {
    out += `${get()},`;
  }
  return out;
}

export function pairs(text: string): string {
  const counts: Map<string, i32> = new Map<string, i32>();
  for (const word of text.split(" ")) {
    counts.set(word, (counts.get(word) ?? 0) + 1);
  }
  let out: string = "";
  for (const [word, count] of counts) {
    out += `${word}:${count} `;
  }
  for (let [word, count] of counts.entries()) {
    word += "?";
    count *= 10;
    out += `${word}${count};`;
  }
  const later: (() => string)[] = [];
  for (const [word, count] of counts) {
    later.push((): string => `${count}${word}`);
    if (word === "stop") {
      break;
    }
    counts.delete("gone");
  }
  for (const get of later) {
    out += get();
  }
  return out;
}

export function grouped(n: i32): i32 {
  const groups: Map<i32, i32[]> = new Map();
  for (let i: i32 = 0; i < n; i++) {
    const list: i32[] = groups.get(i % 3) ?? [];
    list.push(i);
    groups.set(i % 3, list);
  }
  let total: i32 = 0;
  for (const [key, list] of groups) {
    if (key > 1) {
      continue;
    }
    total += key * 100 + list.length;
  }
  return total;
}
