// Abstract properties: a base that needs every subclass to have a field.

abstract class Shape {
  abstract sides: number;
  abstract readonly label: string;
  describe(): string {
    return this.label + " has " + this.sides + " sides";
  }
  double(): number {
    return this.sides * 2;
  }
}

class Triangle extends Shape {
  sides: number = 3;
  readonly label: string = "triangle";
}

class Polygon extends Shape {
  sides: number;
  readonly label: string = "polygon";
  constructor(sides: number) {
    super();
    this.sides = sides;
  }
  grow(): void {
    this.sides += 1;
  }
}

abstract class Named extends Shape {
  abstract tag: string;
  full(): string {
    return this.tag + ": " + this.describe();
  }
}

class Square extends Named {
  sides: number = 4;
  readonly label: string = "square";
  tag: string = "sq";
}

function total(shapes: Shape[]): number {
  let sum = 0;
  for (const s of shapes) {
    sum += s.sides;
  }
  return sum;
}

export function describes(n: number): string {
  const shapes: Shape[] = [new Triangle(), new Polygon(n), new Square()];
  let out = "";
  for (const s of shapes) {
    out += s.describe() + ";";
  }
  return out;
}

export function sum(n: number): number {
  return total([new Triangle(), new Polygon(n), new Square()]);
}

export function throughInterface(n: number): string {
  const shape: Shape = new Polygon(n);
  shape.sides = shape.sides + 10;
  return shape.describe() + " " + shape.double() + " " + shape.label;
}

export function chain(): string {
  const named: Named = new Square();
  named.tag = "x";
  return named.full();
}

export function grows(n: number): number {
  const p = new Polygon(n);
  p.grow();
  p.grow();
  return p.double();
}
