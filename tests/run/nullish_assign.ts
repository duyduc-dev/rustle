// `??=` on a record or array slot, and as a value.

interface Item {
  tag: string;
  n: number;
}

export function group(words: string[]): string {
  const out: Record<string, string[]> = {};
  for (const w of words) {
    const k = w.slice(0, 1);
    (out[k] ??= []).push(w);
    (out[w[0]] ??= []).push("!");
  }
  return Object.keys(out)
    .sort()
    .map((k) => `${k}:${(out[k] ?? []).join("+")}`)
    .join(" ");
}

export function counts(words: string[]): string {
  const c: Record<string, number> = {};
  for (const w of words) {
    c[w] ??= 0;
    c[w] += 1;
  }
  return Object.keys(c)
    .sort()
    .map((k) => `${k}${c[k] ?? 0}`)
    .join("");
}

function byTag(items: Item[]): number {
  const seen: Record<string, Item> = {};
  let hits = 0;
  for (const it of items) {
    const first = (seen[it.tag] ??= it);
    if (first !== it) hits += first.n;
  }
  return hits;
}

export function tagged(n: number): number {
  const items: Item[] = [];
  for (let i = 0; i < n; i++) items.push({ tag: i % 2 === 0 ? "even" : "odd", n: i + 1 });
  return byTag(items);
}

class Cache {
  private value: number | null = null;
  get(make: () => number): number {
    return (this.value ??= make());
  }
}

export function cached(n: number): number {
  const c = new Cache();
  let calls = 0;
  const make = (): number => {
    calls++;
    return n;
  };
  return c.get(make) + c.get(make) + calls * 100;
}

export function local(n: number): number {
  let x: number | null = n > 0 ? n : null;
  const y = (x ??= 5) + 1;
  return y * 10 + (x ?? 0);
}
