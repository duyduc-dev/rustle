// A class that `implements` an interface can be used where the interface is wanted.

interface Shape {
  name: string;
  area(): number;
  scale(by: number): number;
}

class Circle implements Shape {
  name: string = "circle";
  r: number;
  constructor(r: number) {
    this.r = r;
  }
  area(): number {
    return 3 * this.r * this.r;
  }
  scale(by: number): number {
    return this.r * by;
  }
}

class Square implements Shape {
  name: string = "square";
  side: number;
  constructor(side: number) {
    this.side = side;
  }
  area(): number {
    return this.side * this.side;
  }
  scale(by: number): number {
    this.side = this.side * by;
    return this.side;
  }
}

interface Counter {
  count(): number;
}

// One class, two interfaces.
class Both implements Shape, Counter {
  name: string = "both";
  n: number = 0;
  area(): number {
    return 1;
  }
  scale(by: number): number {
    return by;
  }
  count(): number {
    this.n += 1;
    return this.n;
  }
}

function describe(s: Shape): string {
  return `${s.name} ${s.area()}`;
}

class Holder {
  shape: Shape;
  constructor(shape: Shape) {
    this.shape = shape;
  }
  total(): number {
    return this.shape.area() * 2;
  }
}

export function shapes(): string {
  const all: Shape[] = [new Circle(2), new Square(3)];
  let out = "";
  for (const s of all) {
    out += describe(s) + ";";
  }
  return out;
}

export function direct(): string {
  return describe(new Square(2));
}

export function maybe(): string {
  let found: Shape | null = null;
  const before = found === null ? "none" : "some";
  found = new Circle(1);
  return before + " " + (found !== null ? found.name : "");
}

export function methods(): number {
  const s: Shape = new Square(2);
  return s.scale(3) + s.area();
}

export function held(): number {
  return new Holder(new Circle(1)).total();
}

export function callback(): number {
  const f = (s: Shape): number => s.area();
  return f(new Circle(1)) + f(new Square(1));
}

export function sameObject(): boolean {
  const a: Shape = new Circle(1);
  const b: Shape = a;
  const c: Shape = new Circle(1);
  return a === b && a !== c;
}

export function twoInterfaces(): number {
  const both = new Both();
  const counter: Counter = both;
  const shape: Shape = both;
  counter.count();
  return counter.count() + shape.area();
}

export function viaOptional(): number {
  let s: Shape | null = new Square(4);
  return s?.area() ?? -1;
}
