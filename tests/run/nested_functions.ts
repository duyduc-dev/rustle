// A `function` declared inside a function: it sees the variables around it and may call itself.

export function fact(n: number): number {
  function go(k: number): number {
    return k <= 1 ? 1 : k * go(k - 1);
  }
  return go(n);
}

export function fib(n: number): number {
  const memo = new Map<number, number>();
  function f(k: number): number {
    if (k < 2) return k;
    const hit = memo.get(k);
    if (hit !== undefined) return hit;
    const v = f(k - 1) + f(k - 2);
    memo.set(k, v);
    return v;
  }
  return f(n);
}

export function reach(n: number): number {
  const seen = new Set<number>();
  let steps = 0;
  function visit(k: number): void {
    if (k <= 0 || seen.has(k)) return;
    seen.add(k);
    steps++;
    visit(k - 1);
    visit(k - 3);
  }
  visit(n);
  return seen.size * 100 + steps;
}

export function twice(n: number): string {
  function double(x: number): number {
    return x * 2;
  }
  function describe(x: number): string {
    return `${x}->${double(x)}`;
  }
  const fns = [double, (x: number): number => x + 1];
  return describe(n) + fns.map((f) => f(n)).join(",");
}

export function arrows(n: number): number {
  const fact = (k: number): number => (k <= 1 ? 1 : k * fact(k - 1));
  const sum: (k: number) => number = (k) => (k <= 0 ? 0 : k + sum(k - 1));
  const plain = (k: number): number => k + 1;
  return fact(n) * 1000 + sum(n) * 10 + plain(n);
}
