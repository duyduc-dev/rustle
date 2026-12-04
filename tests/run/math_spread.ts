// `Math.max` and `Math.min` with a spread among other arguments.

export function biggest(a: number[]): number {
  return Math.max(...a, 0);
}

export function smallest(a: number[]): number {
  return Math.min(100, ...a);
}

export function between(a: number[], b: number[]): number {
  return Math.max(...a, 5, ...b);
}

export function whole(a: i32[]): i32 {
  return Math.min(...a, 7);
}

export function empty(a: number[]): number {
  return Math.max(...a, -1);
}
