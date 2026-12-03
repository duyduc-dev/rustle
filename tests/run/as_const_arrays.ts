// `[...] as const`: a list that cannot be changed.

const DAYS = ["mon", "tue", "wed"] as const;
const PRIMES = [2, 3, 5, 7] as const;
const GRID = [
  [1, 2],
  [3, 4],
] as const;

export function day(i: i32): string {
  return DAYS[i];
}

export function count(): number {
  return DAYS.length + PRIMES.length;
}

export function sumPrimes(): number {
  let total = 0;
  for (const p of PRIMES) {
    total += p;
  }
  return total;
}

export function joined(): string {
  return DAYS.join("/") + PRIMES.indexOf(5) + DAYS.includes("tue");
}

export function grid(r: i32, c: i32): number {
  return GRID[r][c];
}

export function shout(): string[] {
  return DAYS.map((d: string): string => d.toUpperCase());
}

export function local(): number {
  const xs = [1, 2, 3] as const;
  return xs[0] + xs.length;
}

export function copy(): number[] {
  return [...PRIMES, 11];
}

export function wanted(xs: readonly number[]): number {
  return xs.length;
}

export function passed(): number {
  return wanted(PRIMES);
}
