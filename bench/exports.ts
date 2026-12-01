// Exports that take and return arrays, which cost a copy each way. Measured by
// `bench/exports.mjs`. The loops count: in Node 24, `for ... of` over numbers
// is about ten times slower in plain JavaScript.

// Reads every item and does very little with it.
export function sum(values: number[]): number {
  let total: number = 0;
  for (let i: i32 = 0; i < values.length; i++) total += values[i];
  return total;
}

// Changes every item, so the whole array is written back.
export function flipSigns(values: number[]): void {
  for (let i: i32 = 0; i < values.length; i++) values[i] = -values[i];
}

// Returns a new array.
export function squares(values: number[]): number[] {
  return values.map((value: number): number => value * value);
}

// Much work for each item: 200 steps, as in drawing a fractal.
export function orbits(values: number[]): number {
  let total: number = 0;
  for (let i: i32 = 0; i < values.length; i++) {
    const value: number = values[i];
    const start: number = value < 0 ? value : -value;
    let z: number = 0;
    for (let step: i32 = 0; step < 200; step++) z = z * z + start;
    total += z;
  }
  return total;
}

// An array kept in the program, so that a call passes none.
let kept: number[] = [];

export function store(values: number[]): void {
  kept = values.slice();
}

export function sumKept(): number {
  let total: number = 0;
  for (let i: i32 = 0; i < kept.length; i++) total += kept[i];
  return total;
}

export function lengths(words: string[]): number {
  let total: number = 0;
  for (let i: i32 = 0; i < words.length; i++) total += words[i].length;
  return total;
}
