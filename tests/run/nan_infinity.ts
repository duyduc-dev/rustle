// `NaN` and `Infinity` as values, and the `Number` constants for them.

export function limit(n: number): number {
  return n > 0 ? n : Infinity;
}

export function floor(n: number): number {
  return Number.isNaN(n) ? -Infinity : n;
}

export function missing(n: number): number {
  return n === 1 ? NaN : n * 2;
}

export function constants(n: number): number {
  return n === 0
    ? Number.POSITIVE_INFINITY
    : n === 1
      ? Number.NEGATIVE_INFINITY
      : Number.NaN;
}

export function smallest(xs: number[]): number {
  let best = Infinity;
  for (const x of xs) {
    if (x < best) best = x;
  }
  return best;
}

export function compared(n: number): string {
  return `${n < Infinity} ${Number.isNaN(n)} ${Infinity - Infinity} ${-Infinity}`;
}
