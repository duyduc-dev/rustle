// A program of several files: imports of functions, classes, variables and
// types, and the order the files run in.

import { Counter, create, created, double as twice, grow } from "./modules/counter.ts";
import { area, areaAt, loaded, total } from "./modules/shapes.ts";
import type { Shape } from "./modules/shapes.ts";
import { history, note } from "./modules/log.ts";
import type { Lid } from "./modules/types.ts";

export interface Total { sum: number; }

// `twice` and `loaded` come from files that have already run.
const doubled: i32 = twice(loaded);
const last: i32 = note("modules");

export function order(): string {
  return history();
}

export function atLoad(): string {
  return `${loaded} ${doubled} ${last}`;
}

export function areas(radius: number, side: number): number {
  const shapes: Shape[] = [
    { kind: "circle", radius },
    { kind: "square", side },
  ];
  return total(shapes).sum + area(shapes[0]);
}

export function shadowed(n: i32): i32 {
  // A local with the name the function has in its own file.
  const double: i32 = twice(n);
  return double + twice(double);
}

export function mapped(n: i32): string {
  const double: i32[] = [n, n + 1];
  return double.map(twice).join(",");
}

export function counted(name: string, by: i32): string {
  const counter: Counter = new Counter(name);
  counter.add(by);
  counter.add();
  console.log(counter);
  return `${counter.name} ${counter.count}`;
}

// `created` is read from the other file each time.
export function seen(name: string): i32 {
  const before: i32 = created;
  create(name);
  create(name);
  return created * 100 + (created - before);
}

export function grown(n: number): number {
  const values: number[] = [n, 2 * n];
  grow(values);
  grow(values, 10);
  return values[0] + values[1];
}

export function boxed(label: string): string {
  const box: Lid = { label };
  return box.label;
}

export function missing(at: i32): number {
  return areaAt([], at);
}
