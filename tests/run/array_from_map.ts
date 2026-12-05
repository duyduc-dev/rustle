// `Array.from(items, fn)`: the items of a map, a set, an array or a string, each changed by `fn`.
export function maps(n: number): string {
  const m = new Map<string, number>([["a", n], ["b", n + 1]]);
  const pairs: string[] = Array.from(m, ([k, v]) => `${k}=${v}`);
  const keys: string[] = Array.from(m.keys(), (k) => k.toUpperCase());
  const values: number[] = Array.from(m.values(), (v, i) => v * (i + 1));
  return `${pairs.join(",")} ${keys.join("")} ${values.join(",")}`;
}

export function sets(n: number): string {
  const s = new Set<number>([n, n + 1, n]);
  const doubled: number[] = Array.from(s, (x) => x * 2);
  const text: string[] = Array.from(s, (x, i) => `${i}:${x}`);
  return `${doubled.join(",")} ${text.join(",")}`;
}

export function others(word: string): string {
  const letters: string[] = Array.from(word, (c) => c + c);
  const codes: number[] = Array.from(word, (c) => c.charCodeAt(0));
  const copy: number[] = Array.from([3, 1, 2], (x) => x + 1);
  return `${letters.join("")} ${codes.join(",")} ${copy.join(",")}`;
}
