// More of `Math` and `Number`: `fround`, `clz32`, `imul`, `MAX_VALUE`, `MIN_VALUE`.

export function rounds(x: number): number {
  return Math.fround(x);
}

export function zeros(x: number): number {
  return Math.clz32(x);
}

export function product(a: number, b: number): number {
  return Math.imul(a, b);
}

export function limits(): string {
  return `${Number.MAX_VALUE}|${Number.MIN_VALUE}|${Number.MAX_VALUE * 2}`;
}
