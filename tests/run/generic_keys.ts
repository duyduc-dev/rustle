// A generic class may key a Map or a Set by its type parameter.

class Counter<K> {
  private seen = new Map<K, number>();
  private order: K[] = [];
  private unique = new Set<K>();
  add(key: K): number {
    const n = (this.seen.get(key) ?? 0) + 1;
    this.seen.set(key, n);
    this.unique.add(key);
    if (n === 1) this.order.push(key);
    return n;
  }
  distinct(): number {
    return this.unique.size;
  }
  first(): K | undefined {
    return this.order[0];
  }
}

export function words(text: string): string {
  const c = new Counter<string>();
  let last = 0;
  for (const w of text.split(" ")) last = c.add(w);
  return `${c.distinct()} ${last} ${c.first() ?? "-"}`;
}

export function numbers(n: number): string {
  const c = new Counter<number>();
  for (let i = 0; i < n; i++) c.add(i % 3);
  return `${c.distinct()} ${c.add(0)} ${c.first() ?? -1}`;
}
