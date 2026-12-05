// An object type written inline, inside a generic class or function, may name the
// type parameter.

class PQ<T> {
  private heap: { p: number; v: T }[] = [];
  push(p: number, v: T): void {
    this.heap.push({ p, v });
    this.heap.sort((a, b) => a.p - b.p);
  }
  pop(): T | undefined {
    if (this.heap.length === 0) return undefined;
    return this.heap.shift()!.v;
  }
  get size(): number {
    return this.heap.length;
  }
}

function pairs<A>(items: A[]): { index: number; item: A }[] {
  return items.map((item, index) => ({ index, item }));
}

export function queue(n: number): string {
  const q = new PQ<string>();
  q.push(n, "late");
  q.push(1, "early");
  return `${q.pop()}${q.size}${q.pop()}${q.pop()}`;
}

export function numbers(): number {
  const q = new PQ<number>();
  q.push(3, 30);
  q.push(2, 20);
  return (q.pop() ?? 0) + q.size;
}

export function indexed(): string {
  return pairs(["a", "b"])
    .map((p) => `${p.index}${p.item}`)
    .join(",");
}
