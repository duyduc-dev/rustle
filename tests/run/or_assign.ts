// `||=` with a list, an object or a new object on the right: those are never
// falsy, so it is the same as `??=`.

class Cache {
  items: Map<string, number> | undefined = undefined;
  hits: string[] | null = null;
  load(key: string): number {
    const items = (this.items ||= new Map<string, number>());
    (this.hits ||= []).push(key);
    const found = items.get(key);
    if (found !== undefined) return found;
    items.set(key, key.length);
    return -1;
  }
}

export function groups(words: string[]): string {
  const byLetter: Record<string, string[]> = {};
  for (const w of words) {
    (byLetter[w[0]] ||= []).push(w);
  }
  return Object.keys(byLetter)
    .map((k) => `${k}=${byLetter[k]?.join("+")}`)
    .join(";");
}

export function statement(words: string[]): number {
  const byLength: Record<string, number[]> = {};
  for (const w of words) {
    byLength[`${w.length}`] ||= [];
    byLength[`${w.length}`]?.push(w.length);
  }
  return Object.keys(byLength).length;
}

export function cache(key: string): string {
  const c = new Cache();
  return `${c.load(key)}${c.load(key)}${c.hits?.length}`;
}

export function local(n: number): number {
  let list: number[] | undefined = n > 0 ? [n] : undefined;
  list ||= [0, 0];
  return list.length;
}
