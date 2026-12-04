// An object literal with no type written: its type is the shape of its fields.

export function nested(n: number): string {
  const o = { a: n, b: { c: n * 2, d: "x" }, list: [1, 2, n] };
  o.b.c += 1;
  return `${o.a}|${o.b.c}|${o.b.d}|${o.list.length}`;
}

export function same(n: number): number {
  // Two literals of one shape are one type.
  let p = { x: n, y: 1 };
  p = { x: 5, y: n };
  return p.x + p.y;
}

export function json(n: number): string {
  return JSON.stringify({ n, ok: n > 0, tags: ["a", "b"], inner: { v: n } });
}

export function logged(n: number): number {
  const config = { retries: 3, verbose: n > 1 };
  console.log(config, { n });
  return config.retries + n;
}

export function inList(n: number): number {
  const rows = [{ id: 1, hits: n }, { id: 2, hits: n + 1 }];
  let total = 0;
  for (const r of rows) total += r.id * r.hits;
  return total;
}
