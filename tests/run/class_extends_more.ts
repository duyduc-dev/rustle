// Inheritance, the harder parts: constructors that share names, locals and arrows
// in a base constructor, chains of `super`, and parameter properties.

class Base {
  label: string;
  size: number;
  constructor(label: string, count: number) {
    const shown = label.toUpperCase();
    const twice = (x: number): number => x * 2;
    this.label = shown;
    this.size = twice(count);
  }
  info(): string {
    return this.label + ":" + this.size;
  }
}

// The same parameter names as the base, with other values.
class Derived extends Base {
  tag: string;
  extra: number;
  constructor(label: string, count: number) {
    super(label + "!", count + 1);
    this.tag = label;
    this.extra = count;
  }
  info(): string {
    return super.info() + "/" + this.tag + this.extra;
  }
}

class Third extends Derived {
  info(): string {
    return "[" + super.info() + "]";
  }
}

class Point {
  constructor(
    public x: number,
    public y: number,
  ) {}
  sum(): number {
    return this.x + this.y;
  }
}

// No constructor: the base one is used, with its parameter properties.
class Point3 extends Point {
  z: number = 100;
  total(): number {
    return this.sum() + this.z;
  }
}

class Tagged extends Point {
  constructor(
    public name: string,
    x: number,
  ) {
    super(x, x * 10);
  }
  describe(): string {
    return this.name + this.sum();
  }
}

class Kind {
  kind: string = "base";
  items: number[] = [];
  add(n: number): number {
    this.items.push(n);
    return this.items.length;
  }
  show(): string {
    return this.kind + this.items.length;
  }
}

class SubKind extends Kind {
  kind: string = "sub";
  add(n: number): number {
    super.add(n * 2);
    return super.add(n);
  }
}

class Stack {
  protected values: number[] = [];
  push(n: number): void {
    this.values.push(n);
  }
  size(): number {
    return this.values.length;
  }
}

class Peeking extends Stack {
  peek(): number {
    if (this.values.length === 0) {
      return -1;
    }
    return this.values[this.values.length - 1];
  }
}

class Shape {
  area(): number {
    return 0;
  }
  twice(): number {
    return this.area() * 2;
  }
}

class Square extends Shape {
  constructor(private side: number) {
    super();
  }
  area(): number {
    return this.side * this.side;
  }
}

class Cube extends Square {
  area(): number {
    return super.area() * 6;
  }
}

function totalArea(shapes: Shape[]): number {
  let sum = 0;
  for (const s of shapes) {
    sum += s.twice();
  }
  return sum;
}

function chain(b: Base): string {
  return b.info();
}

export function sharedNames(): string {
  const d = new Derived("ab", 4);
  return d.info() + " " + d.label + " " + d.size + " " + d.tag + " " + d.extra;
}

export function threeLevels(): string {
  return new Third("x", 1).info() + chain(new Third("y", 2)) + chain(new Base("z", 3));
}

export function parameterProperties(): number {
  const p = new Point3(1, 2);
  const t = new Tagged("t", 3);
  return p.x + p.y + p.total() + t.x + t.y + t.describe().length;
}

export function redeclaredFields(): string {
  const k = new SubKind();
  const n = k.add(5);
  return k.show() + n + new Kind().show();
}

export function protectedUse(): number {
  const s = new Peeking();
  s.push(3);
  s.push(8);
  return s.peek() * 100 + s.size();
}

export function virtualDispatch(): number {
  return totalArea([new Shape(), new Square(2), new Cube(2)]);
}

export function mixedArray(): string {
  const all: Base[] = [new Base("a", 1), new Derived("b", 2), new Third("c", 3)];
  let out = "";
  for (const b of all) {
    out += b.info() + ";";
  }
  return out;
}
