// `Object.freeze` of an object or list written out: the fields cannot be assigned.
// It is shallow, as in JS: an object or list inside it can still change.

type Mode = "fast" | "slow";

const SETTINGS = Object.freeze({ mode: "fast", retries: 3, inner: { count: 1 }, log: [1] });
const PRIMES = Object.freeze([2, 3, 5, 7]);

function run(mode: Mode): string {
  return mode === "fast" ? "F" : "S";
}

export function settings(n: number): string {
  SETTINGS.inner.count += n;
  SETTINGS.log.push(n);
  return `${run(SETTINGS.mode)}${SETTINGS.retries}${SETTINGS.inner.count}${SETTINGS.log.length}`;
}

export function primes(i: number): number {
  let sum = 0;
  for (const p of PRIMES) sum += p;
  return sum + (PRIMES.at(i) ?? 0) + PRIMES.length + PRIMES.map((p) => p * 2).length;
}

export function local(flag: boolean): string {
  const point = Object.freeze({ x: 1, y: 2 });
  const other = Object.freeze({ x: 3, y: 4 });
  const p = flag ? point : other;
  return `${p.x}${p.y}`;
}
