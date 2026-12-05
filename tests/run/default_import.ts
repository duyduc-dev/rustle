// `export default` and `import name from`: any local name, a function, a class
// or a name declared in the file.

import times from "./default_import/scale.ts";
import Tally from "./default_import/counter.ts";
import max, { twice } from "./default_import/limit.ts";

export function scaled(n: number): number {
  return times(n);
}

export function counted(a: number, b: number): number {
  const t: Tally = new Tally();
  t.add(a);
  return t.add(b);
}

export function capped(n: number): number {
  return Math.min(twice(n), max);
}
