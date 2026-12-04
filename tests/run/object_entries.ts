// `Object.entries(record)` as a list of `[key, value]` pairs.

export function lines(n: number): string {
  const stock: Record<string, number> = { pears: n, apples: 2, plums: n + 5 };
  return Object.entries(stock)
    .map(([name, count]) => `${name}=${count}`)
    .join(",");
}

export function sorted(n: number): string {
  const stock: Record<string, number> = { pears: n, apples: 2, plums: n + 5 };
  const pairs = Object.entries(stock).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
  return pairs.map((p) => p[0]).join(">") + pairs.length;
}

export function total(n: number): number {
  const stock: Record<string, number> = { a: n, b: 2 };
  return Object.entries(stock).reduce((sum, [, count]) => sum + count, 0);
}

export function empty(): number {
  const none: Record<string, string> = {};
  return Object.entries(none).length;
}

export function looped(n: number): string {
  const r: Record<string, number> = { x: n, y: 1 };
  let out = "";
  for (const [k, v] of Object.entries(r)) out += k + v;
  return out;
}
