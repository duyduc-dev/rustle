// `f(...pair)`: a tuple fills the parameters, one for each of its items.

function add(a: number, b: number): number {
  return a + b;
}

function describe(name: string, n: number, on: boolean): string {
  return `${name}:${n}:${on}`;
}

function area(w: number, h: number = 2, d: number = 1): number {
  return w * h * d;
}

class Rect {
  constructor(
    public w: number,
    public h: number,
  ) {}
  scaled(k: number, shift: number): number {
    return this.w * k + this.h + shift;
  }
}

export function sums(a: number, b: number): number {
  const p: [number, number] = [a, b];
  return add(...p) * 2;
}

export function mixed(n: number): string {
  const t: [string, number, boolean] = ["x", n, n > 0];
  return describe(...t);
}

export function defaults(n: number): number {
  const two: [number, number] = [n, 3];
  const three: [number, number, number] = [n, 3, 4];
  return area(...two) + area(...three);
}

export function methods(n: number): number {
  const dims: [number, number] = [n, n + 1];
  const r = new Rect(...dims);
  const args: [number, number] = [2, 5];
  return r.scaled(...args);
}

export function leading(n: number): string {
  const rest: [number, boolean] = [n, true];
  return describe("lead", ...rest);
}
