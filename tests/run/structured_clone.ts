// `structuredClone(x)` gives an independent deep copy.

interface Point {
  x: number;
  y: number;
}

interface Shape {
  name: string;
  points: Point[];
  tags: Record<string, number>;
  note: string | null;
}

function sample(n: number): Shape {
  const points: Point[] = [];
  for (let i = 0; i < n; i++) {
    points.push({ x: i, y: i * 2 });
  }
  return { name: "s" + n, points, tags: { a: n, b: n + 1 }, note: n > 2 ? "big" : null };
}

export function independent(n: number): string {
  const a = sample(n);
  const b = structuredClone(a);
  b.points.push({ x: 100, y: 200 });
  if (b.points.length > 1) {
    b.points[0].x = -5;
  }
  b.tags["c"] = 9;
  b.name = "copy";
  return JSON.stringify(a) + "|" + JSON.stringify(b);
}

export function plain(n: number): number {
  const numbers = [1, 2, 3, n];
  const copy = structuredClone(numbers);
  copy.push(7);
  const text = structuredClone("hi" + n);
  return numbers.length * 100 + copy.length * 10 + text.length;
}
