// A `throw` in a getter or a setter reaches the `try` of whoever reads or writes the property.

class Acc {
  n: number = 0;
  get half(): number {
    if (this.n < 0) {
      throw new RangeError("negative");
    }
    return this.n / 2;
  }
  set value(v: number) {
    if (v > 100) {
      throw new Error("too big");
    }
    this.n = v;
  }
}
export function g(n: number): string {
  const a = new Acc();
  a.n = n;
  try {
    return "ok" + a.half;
  } catch (e) {
    return (e as Error).message;
  }
}
export function s(n: number): string {
  const a = new Acc();
  try {
    a.value = n;
    return "ok";
  } catch (e) {
    return (e as Error).message;
  }
}

export function uncaught(n: number): number {
  const a = new Acc();
  a.n = n;
  return a.half;
}
