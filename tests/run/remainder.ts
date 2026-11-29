// `%` on `number` values takes a shortcut for whole numbers. Every case must still
// give exactly what JS gives, including the sign of zero.

interface Box2 {
  v: number;
}

export function remainder(a: number, b: number): number {
  return a % b;
}

export function compound(a: number, b: number): number {
  let x: number = a;
  x %= b;
  return x;
}

export function inPlaces(a: number, b: number): number {
  const items: number[] = [a];
  items[0] %= b;
  const box: Box2 = { v: a };
  box.v %= b;
  let maybe: number | null = a;
  maybe %= b;
  const held: number = maybe;
  return items[0] + box.v * 3 + held * 7;
}

export function nested(a: number, b: number): number {
  return (a % b) % (b % 7) + 10 * (a % 3);
}

export function literalDivisor(a: number): string {
  return `${a % 7} ${a % -7} ${a % 0} ${a % -1} ${a % 2.5} ${a % 9223372036854775808}`;
}

export function literalDividend(b: number): string {
  return `${7 % b} ${-4 % b} ${-0 % b} ${9223372036854775808 % b} ${-9223372036854775808 % b}`;
}

// Both sides known while compiling.
export function constants(): string {
  return `${-4 % 2} ${4 % -2} ${-0 % 5} ${7 % 0} ${-9223372036854775808 % -1} ${9223372036854775808 % 3} ${5.5 % 2}`;
}

export function integers(a: i32, b: number): number {
  return a % b + b % a;
}
