// `Array.of(a, b)` is `[a, b]`; `void x;` evaluates `x` and does nothing.

let calls = 0;

function tick(): number {
  calls++;
  return calls;
}

export function pair(a: number, b: number): number {
  const xs = Array.of(a, b, a + b);
  return xs.length * 100 + xs[2];
}

export function words(a: string): string {
  return Array.of(a, "b").join("-");
}

export function ignored(n: number, unused: string): number {
  void unused;
  void tick();
  void (n + 1);
  return n + calls;
}
