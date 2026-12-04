// An interface with only a call signature is a function type.

interface BinaryOp {
  (a: number, b: number): number;
}

interface Predicate {
  (text: string): boolean;
}

interface Callback {
  (n: number): void;
}

const add: BinaryOp = (a, b) => a + b;

function apply(op: BinaryOp, x: number, y: number): number {
  return op(x, y);
}

function pick(words: string[], test: Predicate): string[] {
  const out: string[] = [];
  for (const w of words) {
    if (test(w)) {
      out.push(w);
    }
  }
  return out;
}

export function compute(n: number): number {
  const times: BinaryOp = (a, b) => a * b;
  return apply(add, n, 3) * 100 + apply(times, n, 3);
}

export function longWords(text: string, min: number): string {
  const long: Predicate = (w) => w.length >= min;
  return pick(text.split(" "), long).join(",");
}

export function collect(n: number): number {
  let total = 0;
  const each: Callback = (k) => {
    total += k;
  };
  for (let i = 0; i < n; i++) {
    each(i);
  }
  return total;
}
