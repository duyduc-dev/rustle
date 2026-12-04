// `[a, b] as const` with items of different types is a tuple.

interface Item {
  name: string;
  qty: number;
}

export function index(names: string[]): string {
  const items: Item[] = names.map((n, i) => ({ name: n, qty: i + 1 }));
  const byName = new Map(items.map((it) => [it.name, it] as const));
  const found = byName.get("b");
  return `${byName.size}:${found ? found.qty : -1}`;
}

export function pairs(n: number): string {
  const p = [n, "x"] as const;
  const q = [n, n + 1] as const;
  return `${p[0]}${p[1]}${q.length}`;
}
