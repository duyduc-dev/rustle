// `value as Member` on a union: TypeScript believes it, tsrs looks and stops if it is wrong.

interface Circle {
  kind: "circle";
  radius: number;
}
interface Square {
  kind: "square";
  side: number;
}
type Shape = Circle | Square;

const shapes: Shape[] = [
  { kind: "circle", radius: 2 },
  { kind: "square", side: 3 },
];

export function circleRadius(index: number): number {
  const circle = shapes[index] as Circle;
  return circle.radius;
}

export function squareSide(index: number): number {
  return (shapes[index] as Square).side;
}

export function numberOf(n: number): number {
  const value: number | string = n;
  return (value as number) + 1;
}

export function textOf(index: number): string {
  const value: number | string = index > 0 ? "s" + index : index;
  return (value as string).toUpperCase();
}
