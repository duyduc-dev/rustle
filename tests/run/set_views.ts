// `set.values()` and `set.keys()` are the set's own items, in the order they were added.

export function total(items: number[]): number {
  const s = new Set<number>(items);
  let t = 0;
  for (const v of s.values()) t = t * 10 + v;
  return t;
}

export function spread(items: string[]): string {
  const s = new Set<string>(items);
  const a = [...s.keys()];
  const b = Array.from(s.values());
  return a.join("") + "/" + b.length + "/" + [...s.values()].map((x) => x + x).join(",");
}

export function firstItem(items: number[]): number {
  const s = new Set<number>(items);
  return s.values().next().value ?? -1;
}
