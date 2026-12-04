// A parameter with a plain default needs no type: `b = 2` is a `number`.

function scale(a: number, by = 2): number {
  return a * by;
}

function greet(name: string, greeting = "hello", loud = false): string {
  const text = greeting + " " + name;
  return loud ? text.toUpperCase() : text;
}

function shift(a: number, by = -1): number {
  return a + by;
}

class Meter {
  constructor(public unit = "m") {}
  show(n: number, digits = 1): string {
    return n.toFixed(digits) + this.unit;
  }
}

export function scaled(n: number): number {
  return scale(n) + scale(n, 3) + shift(n) + shift(n, 10);
}

export function greeted(name: string): string {
  return greet(name) + "|" + greet(name, "hi") + "|" + greet(name, "yo", true);
}

export function metered(n: number): string {
  const m = new Meter();
  return m.show(n) + " " + m.show(n, 3) + " " + new Meter("km").show(n);
}
