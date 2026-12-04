// `{ [key]: value }` where a `Record` is wanted: the key is worked out when the literal runs.

export function single(k: string, v: number): string {
  const r: Record<string, number> = { [k]: v };
  return JSON.stringify(r);
}

export function mixed(a: string, b: string): string {
  const r: Record<string, number> = { first: 1, [a]: 2, [b + "!"]: 3, [a]: 4 };
  return Object.keys(r)
    .map((key) => `${key}=${r[key] ?? 0}`)
    .join(",");
}

export function numbers(n: number): string {
  const r: Record<number, string> = { [n]: "x", [n + 1]: "y" };
  return Object.keys(r).join(",");
}

export function expression(words: string[]): number {
  const out: Record<string, number> = {};
  for (const w of words) {
    const one: Record<string, number> = { [w.toUpperCase()]: w.length };
    out[w] = one[w.toUpperCase()] ?? 0;
  }
  return Object.keys(out).length;
}
