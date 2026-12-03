// `n.toString(radix)`: whole numbers, fractions, negatives and the special values.

export function radix(n: number, base: number): string {
  return n.toString(base);
}

export function whole(n: i32, base: i32): string {
  return n.toString(base) + "/" + n.toString();
}

export function special(): string {
  const nan = 0 / 0;
  const inf = 1 / 0;
  return nan.toString(2) + " " + inf.toString(16) + " " + (-inf).toString(36);
}

export function tiny(): string {
  return (5e-324).toString(2).length + ":" + (1e300).toString(32) + ":" + (2 ** 70).toString(2).length;
}
