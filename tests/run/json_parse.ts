// JSON.parse: the type that is wanted says what is made, and the text is checked
// against it.

interface Point {
  x: number;
  y: number;
}

interface Owner {
  id: number;
}

interface Item {
  name: string;
  qty: i32;
  tags: string[];
  note?: string;
  owner: Owner | null;
}

export function point(text: string): number {
  const p: Point = JSON.parse(text);
  return p.x * 10 + p.y;
}

export function items(text: string): string {
  const list: Item[] = JSON.parse(text);
  let out = "";
  for (const item of list) {
    const owner = item.owner;
    out += item.name + ":" + item.qty + ":" + item.tags.length;
    const note = item.note;
    if (note !== undefined) {
      out += ":" + note;
    }
    if (owner !== null) {
      out += ":#" + owner.id;
    }
    out += ";";
  }
  return out;
}

export function numbers(text: string): number {
  const list: number[] = JSON.parse(text);
  let sum = 0;
  for (const n of list) {
    sum += n;
  }
  return sum;
}

export function nested(text: string): number {
  const grid: number[][] = JSON.parse(text);
  return grid.length * 100 + (grid.length > 0 ? grid[0].length : 0);
}

export function dictionary(text: string): string {
  const r: Record<string, number> = JSON.parse(text);
  let out = "";
  for (const key in r) {
    out += key + "=" + (r[key] ?? 0) + ",";
  }
  return out;
}

export function words(text: string): string {
  const s: string = JSON.parse(text);
  return s + s.length;
}

export function flag(text: string): boolean {
  const b: boolean = JSON.parse(text);
  return !b;
}

export function maybe(text: string): number {
  const n: number | null = JSON.parse(text);
  return n === null ? -1 : n;
}

export function asserted(text: string): number {
  const p = JSON.parse(text) as Point;
  return p.x + p.y;
}

function made(text: string): Point {
  return JSON.parse(text);
}

export function viaReturn(text: string): number {
  return made(text).y;
}

export function again(text: string): string {
  const p: Point = JSON.parse(text);
  return JSON.stringify(p);
}

export function oneStep(text: string): number {
  const p: Item = JSON.parse(text);
  return p.qty;
}
