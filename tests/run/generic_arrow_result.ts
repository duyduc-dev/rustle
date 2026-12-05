// A generic function called with an arrow function that writes no result type: the
// result is worked out from the arrow's body, once the item type is known.

function uniq<T>(items: T[], key: (x: T) => string): T[] {
  const seen = new Set<string>();
  return items.filter((x) => {
    const k = key(x);
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

function mapAll<A, B>(items: A[], f: (a: A) => B): B[] {
  return items.map((a) => f(a));
}

function groupBy<T, K>(items: T[], key: (t: T) => K): Map<K, T[]> {
  const out = new Map<K, T[]>();
  for (const item of items) {
    const k = key(item);
    const list = out.get(k);
    if (list === undefined) out.set(k, [item]);
    else list.push(item);
  }
  return out;
}

function fold<T, R>(items: T[], start: R, step: (acc: R, x: T) => R): R {
  let acc = start;
  for (const x of items) acc = step(acc, x);
  return acc;
}

export function unique(words: string[]): string {
  return uniq(words, (s) => s.toLowerCase()).join(",");
}

export function lengths(words: string[]): string {
  return mapAll(words, (w) => w.length).join("+");
}

export function shout(words: string[]): string {
  return mapAll(words, (w) => w.toUpperCase() + "!").join(" ");
}

export function flags(nums: number[]): string {
  return mapAll(nums, (n) => n > 2).join();
}

export function grouped(words: string[]): string {
  const g = groupBy(words, (w) => w.length);
  return [...g.keys()].map((k) => `${k}:${g.get(k)?.length}`).join(",");
}

export function total(nums: number[]): number {
  return fold(nums, 0, (acc, x) => acc + x * 2);
}

export function joined(nums: number[]): string {
  return fold(nums, "", (acc, x) => acc + x);
}
