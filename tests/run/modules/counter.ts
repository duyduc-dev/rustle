import { note } from "./log.ts";
import type { Name } from "./shapes.ts";

const step: i32 = 2;

export let created: i32 = 0;
export const counterLoaded: i32 = note("counter");

export class Counter {
  count: i32 = 0;
  readonly name: Name;

  constructor(name: Name) {
    this.name = name;
  }

  add(by: i32 = step): i32 {
    if (by < 0) throw new Error("cannot count down"); // stop: down
    this.count += by;
    return this.count;
  }
}

export function create(name: Name): Counter {
  created += 1;
  return new Counter(name);
}

export function double(n: i32): i32 {
  return n * 2; // stop: double
}

export function grow(values: number[], by: number = 1): void {
  for (let i: i32 = 0; i < values.length; i++) values[i] += by;
}
