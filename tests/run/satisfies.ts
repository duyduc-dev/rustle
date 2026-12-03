// `value satisfies T` checks the value against `T` and keeps its own type.

interface Point {
  x: number;
  y: number;
}

type Mode = "fast" | "slow";

const ORIGIN = { x: 0, y: 0 } satisfies Point;
const MODE = "fast" satisfies Mode;

export function origin(): number {
  return ORIGIN.x + ORIGIN.y;
}

export function moved(dx: number): number {
  const p = { x: dx, y: 2 } satisfies Point;
  return p.x + p.y;
}

export function modeLength(): number {
  return MODE.length;
}

export function list(): number {
  const xs = [1, 2, 3] satisfies number[];
  return xs.length + xs[2];
}

export function widened(n: number): string {
  // The value is still a `number`, not the union it was checked against.
  const v = n satisfies number | string;
  return v.toFixed(1);
}

export function inCall(n: number): number {
  return Math.max(n satisfies number, 3);
}
