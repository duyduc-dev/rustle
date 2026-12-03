// `Array.from({ length }, fn)` alone needs the array runtime.

export function range(n: i32): number {
  let total = 0;
  for (const x of Array.from({ length: n }, (_, i) => i * 2)) {
    total += x;
  }
  return total;
}
