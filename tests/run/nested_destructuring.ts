// A pattern inside a pattern: `const { p: { x, y } } = a`, `const [[a, b], c] = pairs`.

interface Point {
  x: number;
  y: number;
}

interface Shape {
  name: string;
  at: Point;
  size: { w: number; h: number };
}

export function shape(n: number): string {
  const s: Shape = { name: "box", at: { x: n, y: n + 1 }, size: { w: 2, h: 3 } };
  const {
    name,
    at: { x, y },
    size: { w: width, h },
  } = s;
  return `${name}@${x},${y} ${width}x${h}`;
}

export function pairs(n: number): number {
  const rows: [[number, number], number] = [[n, n * 2], 7];
  const [[a, b], c] = rows;
  return a + b + c;
}

function area({ size: { w, h } }: Shape): number {
  return w * h;
}

export function param(n: number): number {
  return area({ name: "p", at: { x: 0, y: 0 }, size: { w: n, h: n + 1 } });
}

export function mixed(n: number): string {
  const data: { list: [string, number][] } = { list: [["a", n]] };
  const {
    list: [[key, value]],
  } = data;
  return `${key}${value}`;
}
