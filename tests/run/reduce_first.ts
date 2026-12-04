// `reduce` and `reduceRight` without an initial value start from an item.

export function sum(xs: number[]): number {
  return xs.reduce((a, b) => a + b);
}

export function biggest(xs: number[]): number {
  return xs.reduce((a, b) => (b > a ? b : a));
}

export function joined(xs: string[]): string {
  return xs.reduce((a, b) => a + "-" + b);
}

export function fromRight(xs: string[]): string {
  return xs.reduceRight((a, b) => a + b);
}

export function indexed(xs: number[]): number {
  return xs.reduce((a, b, i) => a + b * i);
}

export function emptyIsFine(xs: number[]): number {
  return xs.length === 0 ? -1 : xs.reduce((a, b) => a * b);
}
