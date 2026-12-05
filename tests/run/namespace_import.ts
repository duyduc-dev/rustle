// `import * as g from "./file"`: use `g.name` for functions, classes, values
// and types.

import * as g from "./namespace_import/geometry.ts";

export function area(w: number, h: number): number {
  const box: g.Box = new g.Box(w, h);
  return box.area() * g.unit;
}

export function far(x: number, y: number): number {
  const origin: g.Point = { x: 0, y: 0 };
  const there: g.Point = { x, y };
  return g.dist(origin, there);
}
