interface Point {
  x: number;
  y: number;
}

class Counter {
  n: number = 0;

  add(by: number): number {
    this.n += by;
    return this.n;
  }
}

const base: number = 10;

function shift(p: Point): number {
  return p.x + p.y + base;
}

export { Counter, base, shift as moved };
export type { Point };
