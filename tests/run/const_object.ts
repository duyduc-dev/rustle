// `{ ... } as const`: an object whose fields cannot change, with the literal types
// of its values.

type Mode = "fast" | "slow";

const DEFAULTS = { mode: "fast", retries: 3, verbose: false } as const;
const LIMITS = { low: 1, high: { value: 10, unit: "ms" }, tags: ["a", "b"] } as const;

function run(mode: Mode): string {
  return mode === "fast" ? "F" : "S";
}

export function defaults(): string {
  return `${run(DEFAULTS.mode)}${DEFAULTS.retries}${DEFAULTS.verbose}`;
}

export function nested(n: number): string {
  const total = LIMITS.low + LIMITS.high.value + n;
  return `${total}${LIMITS.high.unit}${LIMITS.tags.length}${LIMITS.tags[1]}`;
}

export function local(flag: boolean): string {
  const pick = { name: "x", size: 2 } as const;
  const same = { name: "y", size: 3 } as const;
  return flag ? pick.name + pick.size : same.name + same.size;
}

export function inLoop(): number {
  const points = [{ x: 1, y: 2 } as const, { x: 3, y: 4 } as const];
  let sum = 0;
  for (const p of points) sum += p.x * p.y;
  return sum;
}
