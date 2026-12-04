// Two functions are equal only if they are the same one, as in JS.

type Handler = (n: number) => number;

class Emitter {
  private handlers: Handler[] = [];
  on(h: Handler): () => void {
    this.handlers.push(h);
    return () => {
      this.handlers = this.handlers.filter((x) => x !== h);
    };
  }
  emit(n: number): number {
    let total = 0;
    for (const h of this.handlers) total += h(n);
    return total;
  }
  has(h: Handler): boolean {
    return this.handlers.some((x) => x === h);
  }
}

export function listeners(n: number): number {
  const e = new Emitter();
  const double: Handler = (x) => x * 2;
  const triple: Handler = (x) => x * 3;
  const offDouble = e.on(double);
  e.on(triple);
  const before = e.emit(n);
  offDouble();
  return before * 1000 + e.emit(n);
}

export function same(n: number): string {
  const a: Handler = (x) => x + n;
  const b: Handler = (x) => x + n;
  const c = a;
  return `${a === b} ${a === c} ${a !== b} ${a !== c}`;
}

export function present(n: number): string {
  const e = new Emitter();
  const f: Handler = (x) => x - n;
  const g: Handler = (x) => x - n;
  e.on(f);
  return `${e.has(f)} ${e.has(g)}`;
}

export function maybe(n: number): boolean {
  const f: Handler | null = n > 0 ? (x) => x : null;
  const g: Handler | null = f;
  return f === g && f !== null;
}
