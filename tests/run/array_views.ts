// `keys()`, `values()` and `entries()` as values, not only in a loop.

export function arrays(n: number): string {
  const a: string[] = ["x", "y", "z"];
  const keys = [...a.keys()];
  const values = Array.from(a.values());
  const entries = [...a.entries()];
  const pairs = entries.map(([i, v]) => `${i}${v}`).join(",");
  return `${keys.join("")}|${values.join("")}|${pairs}|${n + keys.length}`;
}

export function maps(): string {
  const m = new Map<string, number>([["a", 1], ["b", 2]]);
  const keys = [...m.keys()];
  const values = Array.from(m.values());
  const total = values.reduce((sum, v) => sum + v, 0);
  return `${keys.join("")}|${total}|${[...m.entries()].length}`;
}

export function sets(): string {
  const s = new Set<number>([3, 1, 3, 2]);
  const values = [...s.values()];
  const keys = Array.from(s.keys());
  const entries = [...s.entries()];
  return `${values.join("")}|${keys.join("")}|${entries.map(([a, b]) => `${a}${b}`).join(",")}`;
}

export function empty(): number {
  const a: number[] = [];
  return [...a.keys()].length + [...a.entries()].length;
}
