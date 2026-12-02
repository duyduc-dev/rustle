// `new Map([[key, value], ...])` starts a map with entries, as in JS.

export function listed(): string {
  const m = new Map<string, number>([
    ["b", 2],
    ["a", 1],
    ["c", 3],
  ]);
  let out = `${m.size}`;
  m.forEach((value, key) => {
    out += ` ${key}=${value}`;
  });
  return out;
}

// A repeated key keeps its first place and takes the last value.
export function repeated(): string {
  const m = new Map<string, number>([
    ["x", 1],
    ["y", 2],
    ["x", 3],
  ]);
  const parts: string[] = [];
  for (const key of m.keys()) {
    parts.push(`${key}${m.get(key) ?? 0}`);
  }
  return parts.join(",");
}

export function inferred(n: number): string {
  const m = new Map([
    [1, "one"],
    [n, "n"],
  ]);
  return `${m.size} ${m.get(1) ?? "-"} ${m.get(n) ?? "-"} ${m.get(99) ?? "-"}`;
}

export function empty(): number {
  const m = new Map<string, number>([]);
  m.set("k", 1);
  return m.size;
}
