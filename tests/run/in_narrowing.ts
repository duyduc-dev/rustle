// `"a" in x` tells the members of a union apart by a property only one has.

interface Circle {
  radius: number;
}

interface Rect {
  width: number;
  height: number;
}

interface Tagged {
  kind: "dot";
  label: string;
}

type Shape = Circle | Rect;

function area(shape: Shape): number {
  if ("radius" in shape) {
    return 3 * shape.radius * shape.radius;
  }
  return shape.width * shape.height;
}

function describe(shape: Shape): string {
  return "width" in shape ? "rect " + shape.width : "circle " + shape.radius;
}

function perimeter(shape: Shape): number {
  if (!("radius" in shape)) {
    return 2 * (shape.width + shape.height);
  }
  return 6 * shape.radius;
}

export function circle(radius: number): string {
  const shape: Shape = { radius };
  return area(shape) + "/" + describe(shape) + "/" + perimeter(shape);
}

export function rect(width: number, height: number): string {
  const shape: Shape = { width, height };
  return area(shape) + "/" + describe(shape) + "/" + perimeter(shape);
}

export function listed(n: i32): number {
  const shapes: Shape[] = [];
  for (let i = 0; i < n; i++) {
    shapes.push(i % 2 === 0 ? { radius: i } : { width: i, height: 2 });
  }
  let total = 0;
  for (const shape of shapes) {
    total += area(shape);
  }
  return total;
}

export function orNull(flag: boolean): string {
  const shape: Shape | null = flag ? { radius: 2 } : null;
  if (shape !== null && "radius" in shape) {
    return "r" + shape.radius;
  }
  return "none";
}
