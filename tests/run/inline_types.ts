// An object type written where it is used: `{ x: number }`.

interface Order {
  id: i32;
  customer: { name: string; vip: boolean };
  items: { sku: string; qty: i32 }[];
}

type Shape = { kind: "circle"; r: number } | { kind: "square"; side: number };

class Cursor {
  at: { x: number; y: number } = { x: 0, y: 0 };
  move(dx: number, dy: number): void {
    this.at = { x: this.at.x + dx, y: this.at.y + dy };
  }
}

function parse(line: string): { name: string; qty: number } | null {
  const at = line.indexOf(":");
  if (at < 0) {
    return null;
  }
  return { name: line.slice(0, at), qty: parseInt(line.slice(at + 1), 10) };
}

function shifted(p: { x: number; y: number }, dx: number): { x: number; y: number } {
  return { x: p.x + dx, y: p.y };
}

function area(s: Shape): number {
  switch (s.kind) {
    case "circle":
      return 3 * s.r * s.r;
    case "square":
      return s.side * s.side;
  }
}

export function parsed(line: string): string {
  const p = parse(line);
  if (p === null) {
    return "none";
  }
  return p.name + "=" + p.qty;
}

export function sameShape(n: number): number {
  const a: { x: number; y: number } = { x: n, y: 1 };
  const b = shifted(a, 10);
  const c: { x: number; y: number } = b;
  return c.x * 10 + c.y;
}

export function orders(count: i32): string {
  const o: Order = {
    id: count,
    customer: { name: "ann", vip: count > 1 },
    items: [],
  };
  for (let i: i32 = 0; i < count; i += 1) {
    o.items.push({ sku: "s" + i, qty: i + 1 });
  }
  let qty: i32 = 0;
  for (const item of o.items) {
    qty += item.qty;
  }
  return o.customer.name + (o.customer.vip ? "!" : "") + qty + o.items.length;
}

export function shapes(side: number): number {
  const list: Shape[] = [{ kind: "circle", r: 2 }, { kind: "square", side }];
  let total = 0;
  for (const s of list) {
    total += area(s);
  }
  return total;
}

export function cursor(n: i32): number {
  const c = new Cursor();
  for (let i: i32 = 0; i < n; i += 1) {
    c.move(1, 2);
  }
  return c.at.x * 100 + c.at.y;
}

export function arrowParam(n: number): number {
  const add = (p: { a: number; b: number }): number => p.a + p.b;
  return add({ a: n, b: 1 });
}

export function optionalMember(flag: boolean): string {
  const o: { name: string; nick?: string } = flag ? { name: "a", nick: "b" } : { name: "a" };
  return o.name + (o.nick ?? "-");
}
