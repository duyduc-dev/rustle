// A class with `toString()` can be turned into text, as in JS.

class Point {
  constructor(
    public x: number,
    public y: number,
  ) {}
  toString(): string {
    return "(" + this.x + ", " + this.y + ")";
  }
}

interface Shape {
  area(): number;
  toString(): string;
}

class Square implements Shape {
  constructor(public side: number) {}
  area(): number {
    return this.side * this.side;
  }
  toString(): string {
    return "Square " + this.side;
  }
}

export function template(n: number): string {
  const p = new Point(n, n * 2);
  return `point ${p} and ${new Point(1, 2)}`;
}

export function joined(n: number): string {
  const p = new Point(n, 0);
  return "left " + p + " / " + p + " right";
}

export function wrapped(n: number): string {
  return String(new Point(n, -n));
}

export function shapes(n: number): string {
  const s: Shape = new Square(n);
  return `${s} has area ${s.area()}`;
}
