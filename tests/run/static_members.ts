// `static` fields and methods of classes.

import { Ids, Point as Far } from "./static_members/ids.ts";

const before: string = "early";

class Point {
  static readonly origin: string = "0,0";
  static made: i32 = 0;
  // The constructor counts in `made`, which must therefore come first.
  static readonly unit: Point = new Point(1, 1);
  static last: Point | null = null;
  static history: string[] = [];
  static scale = 2;
  static label = `${before} ${Point.origin}`;
  static note?: string;
  static parse: (text: string) => i32 = (text: string): i32 => text.length;
  private static secret: i32 = 41;

  x: i32;
  y: i32;

  constructor(x: i32, y: i32) {
    this.x = x;
    this.y = y;
    Point.made++;
  }

  static at(x: i32, y: i32 = 5): Point {
    const point = new Point(x, y);
    Point.last = point;
    Point.history.push(point.text());
    return point;
  }

  static reveal(): i32 {
    Point.secret += 1;
    return Point.secret;
  }

  static fact(n: i32): i32 {
    return n <= 1 ? 1 : n * Point.fact(n - 1);
  }

  text(): string {
    return `${this.x},${this.y}`;
  }

  // A static member and a member of each object may share a name.
  scale(): number {
    return this.x * Point.scale + Point.secret;
  }
}

class Table {
  static total: i32 = Point.made * 10;
  static first: Point = Point.at(7);
}

const startingTotal: i32 = Table.total;

export function statics(n: i32): string {
  const made: Point[] = [];
  for (let i: i32 = 0; i < n; i++) made.push(Point.at(i, n));
  const last = Point.last;
  let seen = "none";
  if (last !== null) seen = last.text();
  Point.scale += n;
  Point.scale *= 2;
  Point.note ??= "first";
  Point.note ??= "second";
  const wholes: i32[] = [1, 2];
  const texts = wholes.map(Point.fact);
  return `${Point.origin} ${Point.unit.text()} ${Point.made} ${seen} ${Point.history.join(";")} ${Point.scale} ${Point.label} ${Point.note ?? "-"} ${Point.parse("four")} ${Point.reveal()} ${Point.fact(n)} ${texts.join()} ${startingTotal} ${Table.first.text()} ${Point.unit.scale()}`;
}

export function taken(n: i32): string {
  let out = "";
  for (let i: i32 = 0; i < n; i++) out += Ids.take() + " ";
  Ids.next += 100;
  console.log(Point.unit, Point.history, Ids.next, Far.origin);
  return `${out}${Ids.next} ${Far.origin} ${Point.origin}`;
}

export function narrowed(): string {
  const note = Point.note;
  if (note !== undefined) return note;
  if (Point.last === null) return "empty";
  return "some";
}
