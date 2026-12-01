import { note } from "./log.ts";
// Only a type: this circle of files is no circle when the program runs.
import type { Total } from "../modules.ts";

export const loaded: i32 = note("shapes");

export interface Circle { kind: "circle"; radius: number; }
export interface Square { kind: "square"; side: number; }
export type Shape = Circle | Square;
export type Name = string;

export function area(shape: Shape): number {
  switch (shape.kind) {
    case "circle":
      return 3 * shape.radius * shape.radius;
    case "square":
      return shape.side * shape.side;
  }
}

export function total(shapes: Shape[]): Total {
  let sum: number = 0;
  for (const shape of shapes) sum += area(shape);
  return { sum };
}

export function areaAt(shapes: Shape[], at: i32): number {
  return area(shapes[at]); // stop: shape
}
