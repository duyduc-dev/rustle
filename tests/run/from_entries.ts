// `Object.fromEntries(pairs)` and `new Map(pairs)` from a list of `[key, value]` pairs.

export function lengths(words: string[]): string {
  const r: Record<string, number> = Object.fromEntries(
    words.map((w): [string, number] => [w, w.length]),
  );
  return Object.keys(r)
    .map((k) => `${k}=${r[k] ?? 0}`)
    .join(",");
}

export function doubledOf(n: number): string {
  const c: Record<string, number> = {};
  c["a"] = n;
  c["b"] = n + 1;
  return doubled(c);
}

function doubled(counts: Record<string, number>): string {
  const out: Record<string, number> = Object.fromEntries(
    Object.keys(counts).map((k): [string, number] => [k, (counts[k] ?? 0) * 2]),
  );
  return JSON.stringify(out);
}

export function lastWins(n: number): number {
  const pairs: [string, number][] = [];
  for (let i = 0; i < n; i++) pairs.push([i % 2 === 0 ? "even" : "odd", i]);
  const r: Record<string, number> = Object.fromEntries(pairs);
  return (r["even"] ?? -1) * 100 + (r["odd"] ?? -1);
}

export function mapOf(words: string[]): string {
  const pairs: [string, number][] = words.map((w): [string, number] => [w, w.length]);
  const m = new Map<string, number>(pairs);
  let t = "";
  for (const [k, v] of m) t += `${k}${v}`;
  return `${m.size}:${t}`;
}
