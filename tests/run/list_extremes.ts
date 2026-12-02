// `Math.max(...list)` and `Math.min(...list)`.

export function widest(values: number[]): number {
  return Math.max(...values);
}

export function narrowest(values: number[]): number {
  return Math.min(...values);
}

export function biggestWhole(values: i32[]): i32 {
  const best: i32 = Math.max(...values);
  return best;
}

export function smallestWhole(values: i32[]): i32 {
  const best: i32 = Math.min(...values);
  return best;
}

// The list is made where it is spread.
export function ofCopy(values: i32[]): i32 {
  return Math.max(...values.map((v: i32): i32 => v * 2));
}

export function spread(first: number, others: number[]): number {
  return Math.max(first, Math.min(...others));
}
