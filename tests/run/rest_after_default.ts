// A rest parameter after parameters that have a default value or are optional.
function sum(base: number = 10, ...more: number[]): number {
  let total = base;
  for (const m of more) total += m;
  return total;
}

function join(sep: string = ",", prefix?: string, ...parts: string[]): string {
  return (prefix ?? "") + parts.join(sep);
}

function head(first: number, second: number = 5, ...rest: number[]): number {
  return first * 100 + second * 10 + rest.length;
}

class Totals {
  constructor(private start: number = 1, ...extra: number[]) {
    for (const e of extra) this.start += e;
  }
  value(): number {
    return this.start;
  }
  add(by: number = 1, ...more: number[]): number {
    return this.start + by + more.length;
  }
}

export function sums(a: number, b: number): number {
  return sum() + sum(a) + sum(a, b) + sum(a, b, a, b);
}

export function joins(sep: string): string {
  return join() + "|" + join(sep) + "|" + join(sep, "p:") + "|" + join(sep, "p:", "x", "y", "z");
}

export function heads(n: number): number {
  const more: number[] = [n, n];
  return head(1) + head(1, 2) + head(1, 2, 3) + head(n, n, ...more);
}

export function classes(n: number): number {
  const a = new Totals();
  const b = new Totals(n);
  const c = new Totals(n, 1, 2, 3);
  return a.value() + b.value() + c.value() + c.add() + c.add(2) + c.add(2, 7, 8);
}
