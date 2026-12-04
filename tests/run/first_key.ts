// `map.keys().next().value`: the first key or value, `undefined` when empty.

export function firstKey(words: string[]): string {
  const m = new Map<string, number>();
  for (const w of words) m.set(w, w.length);
  return m.keys().next().value ?? "none";
}

export function firstValue(words: string[]): number {
  const m = new Map<string, number>();
  for (const w of words) m.set(w, w.length);
  return m.values().next().value ?? -1;
}

export function oldest(words: string[]): string {
  // an LRU drops the first key that was set
  const m = new Map<string, number>();
  for (const w of words) {
    m.delete(w);
    m.set(w, 1);
    if (m.size > 2) {
      const old = m.keys().next().value;
      if (old !== undefined) m.delete(old);
    }
  }
  return [...m.keys()].join(",");
}
