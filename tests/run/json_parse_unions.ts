// JSON.parse of unions: objects told apart by `kind`, and values told apart by what
// they are.

interface Circle {
  kind: "circle";
  r: number;
}

interface Square {
  kind: "square";
  side: number;
  tags: string[];
}

interface Empty {
  kind: "empty";
}

type Shape = Circle | Square | Empty;

interface Drawing {
  title: string;
  main: Shape;
  extras: Shape[];
  id: number | string;
}

function area(s: Shape): number {
  switch (s.kind) {
    case "circle":
      return 3 * s.r * s.r;
    case "square":
      return s.side * s.side + s.tags.length;
    case "empty":
      return 0;
  }
}

export function one(text: string): number {
  const s: Shape = JSON.parse(text);
  return area(s);
}

export function many(text: string): string {
  const list: Shape[] = JSON.parse(text);
  let out = "";
  for (const s of list) {
    out += s.kind + "=" + area(s) + ";";
  }
  return out;
}

export function maybe(text: string): string {
  const s: Shape | null = JSON.parse(text);
  return s === null ? "none" : s.kind;
}

export function drawing(text: string): string {
  const d: Drawing = JSON.parse(text);
  let out = d.title + ":" + area(d.main) + ":" + d.extras.length + ":";
  const id = d.id;
  out += typeof id === "number" ? "n" + id : "s" + id;
  return out;
}

export function mixed(text: string): string {
  const v: number | string = JSON.parse(text);
  return typeof v === "number" ? "n" + (v + 1) : "s" + v.length;
}

export function many3(text: string): string {
  const list: (number | string | boolean | null)[] = JSON.parse(text);
  let out = "";
  for (const v of list) {
    if (v === null) {
      out += "null,";
    } else if (typeof v === "boolean") {
      out += (v ? "yes" : "no") + ",";
    } else if (typeof v === "number") {
      out += "n" + v + ",";
    } else {
      out += "s" + v + ",";
    }
  }
  return out;
}

export function again(text: string): string {
  const s: Shape[] = JSON.parse(text);
  return JSON.stringify(s);
}
