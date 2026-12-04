// `keyof T` for an interface, a class or a type written inline: a union of texts.

interface Point {
  x: number;
  y: number;
}

interface Point3 extends Point {
  z: number;
}

class Account {
  owner: string = "";
  private secret: number = 1;
  balance: number = 0;

  constructor(public id: i32) {}

  deposit(amount: number): void {
    this.balance += amount;
  }
}

type Axis = keyof Point;

function pick(point: Point, axis: Axis): number {
  switch (axis) {
    case "x":
      return point.x;
    case "y":
      return point.y;
  }
}

export function axes(x: number, y: number): string {
  const point: Point = { x, y };
  const keys: Axis[] = ["x", "y"];
  let out = "";
  for (const key of keys) {
    out += key + "=" + pick(point, key) + ";";
  }
  return out;
}

export function inherited(which: number): string {
  const key: keyof Point3 = which === 0 ? "x" : which === 1 ? "z" : "y";
  return key.toUpperCase();
}

export function members(which: number): string {
  const key: keyof Account = which === 0 ? "owner" : which === 1 ? "deposit" : "id";
  return key;
}

export function counts(): string {
  const seen: Record<keyof Point, number> = { x: 1, y: 2 };
  const inline: keyof { a: number; b: string } = "b";
  return seen.x + seen.y + inline;
}
