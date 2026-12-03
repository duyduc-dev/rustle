// Abstract classes: a base that is never made itself. Its methods may call the
// abstract ones, which each subclass fills in.

abstract class Shape {
  name: string;
  constructor(name: string) {
    this.name = name;
  }
  abstract area(): number;
  protected abstract scale(by: number): number;
  describe(): string {
    return this.name + " " + this.area() + " " + this.scale(2);
  }
}

class Square extends Shape {
  side: number;
  constructor(side: number) {
    super("square");
    this.side = side;
  }
  area(): number {
    return this.side * this.side;
  }
  protected scale(by: number): number {
    return this.side * by;
  }
}

// An abstract class may extend another and leave some members to its own subclasses.
abstract class Round extends Shape {
  radius: number;
  constructor(radius: number) {
    super("round");
    this.radius = radius;
  }
  protected scale(by: number): number {
    return this.radius * by;
  }
  abstract label(): string;
  full(): string {
    return this.label() + ":" + this.describe();
  }
}

class Disc extends Round {
  area(): number {
    return 3 * this.radius * this.radius;
  }
  label(): string {
    return "disc";
  }
}

class Ring extends Disc {
  label(): string {
    return "ring/" + super.label();
  }
}

function total(shapes: Shape[]): number {
  let sum = 0;
  for (const s of shapes) {
    sum += s.area();
  }
  return sum;
}

export function describes(side: number, radius: number): string {
  const shapes: Shape[] = [new Square(side), new Disc(radius), new Ring(radius + 1)];
  let out = "";
  for (const s of shapes) {
    out += s.describe() + ";";
  }
  return out;
}

export function areas(side: number, radius: number): number {
  return total([new Square(side), new Disc(radius)]);
}

export function chain(radius: number): string {
  const r: Round = new Ring(radius);
  return r.full();
}

export function nullable(flag: boolean): string {
  const s: Shape | null = flag ? new Square(2) : null;
  return s !== null ? s.describe() : "none";
}
