// A parameter that takes an object apart: `({ width, height }: Size)`.

interface Size {
  width: number;
  height: number;
}

interface Item {
  name: string;
  count: i32;
  tags: string[];
  note?: string;
  next: Item | null;
}

class Point {
  x: i32;
  y: i32;
  constructor({ x, y }: Point3) {
    this.x = x;
    this.y = y;
  }
  moved({ x: dx, y: dy }: Point3): Point3 {
    return { x: this.x + dx, y: this.y + dy };
  }
}

interface Point3 {
  x: i32;
  y: i32;
}

const unit: Size = { width: 1, height: 1 };
let seen = "";

function area({ width, height }: Size): number {
  return width * height;
}

function sized({ width, height }: Size = { width: 3, height: 4 }): number {
  return width + height;
}

function two(first: number, { width: w }: Size, { height: h }: Size, last: number): string {
  return `${first} ${w} ${h} ${last}`;
}

const perimeter = ({ width, height }: Size): number => 2 * (width + height);

// The names are variables of the function: they may be assigned, and the object
// does not change with them, nor they with it.
function change(item: Item, { name, count, tags }: Item): string {
  item.name = "changed";
  item.count += 100;
  item.tags.push("late");
  const before = `${name},${count},${tags.join("+")}`;
  name += "!";
  count++;
  tags = ["own"];
  return `${before} ${name},${count},${tags.join()} ${item.name},${item.count},${item.tags.join("+")}`;
}

function later({ name, count }: Item): string {
  const grow = (): void => {
    count += 10;
    seen += name;
  };
  grow();
  grow();
  return `${count}`;
}

function missing({ note, next }: Item): string {
  if (next !== null) {
    return `${note ?? "-"} ${next.name}`;
  }
  return note ?? "none";
}

function build(n: i32): Item[] {
  const items: Item[] = [];
  for (let i: i32 = 0; i < n; i++) {
    items.push({ name: `i${i}`, count: i, tags: [`t${i}`], next: i > 0 ? items[i - 1] : null });
  }
  return items;
}

export function shapes(w: number, h: number): string {
  const size: Size = { width: w, height: h };
  return `${area(size)} ${area(unit)} ${sized()} ${sized(size)} ${perimeter(size)} ${two(1, size, unit, 2)}`;
}

export function items(n: i32): string {
  const all = build(n);
  const names = all.map(({ name }: Item): string => name);
  const total = all.reduce((sum: i32, { count }: Item): i32 => sum + count, 0);
  const found = all.filter(({ count, tags }: Item): boolean => count > 0 && tags.length > 0);
  all.forEach(({ name: label }: Item): void => {
    seen += label;
  });
  return `${names.join()} ${total} ${found.length}`;
}

export function changes(n: i32): string {
  seen = "";
  const all = build(n + 1);
  const item = all[n];
  const changed = change(item, item);
  return `${changed} | ${later(item)} ${item.count} ${missing(item)} ${seen}`;
}

export function points(a: i32, b: i32): string {
  const point = new Point({ x: a, y: b });
  const { x, y }: Point3 = point.moved({ x: b, y: a });
  return `${point.x} ${point.y} ${x} ${y}`;
}
