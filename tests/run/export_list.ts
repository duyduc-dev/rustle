// `export { a, b as c }` lists, in another file and in the file being built.

import { Counter, base, moved } from "./export_list/lib.ts";
import type { Point } from "./export_list/lib.ts";

function triple(n: number): number {
  return n * 3;
}

function hidden(n: number): number {
  return n + 1;
}

export function total(a: number, b: number): number {
  const c: Counter = new Counter();
  c.add(a);
  const p: Point = { x: a, y: b };
  return c.add(b) + moved(p) + base + hidden(0);
}

export { triple };
