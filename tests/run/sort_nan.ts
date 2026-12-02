// `sort` with a comparison that is not consistent: `a - b` with a `NaN`.

export function byDifference(values: number[]): number[] {
  return values.sort((a: number, b: number): number => a - b);
}

export function descending(values: number[]): number[] {
  return values.sort((a: number, b: number): number => b - a);
}
