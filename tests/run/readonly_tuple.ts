// `readonly [a, b]`: a tuple that is only read. `tsc` refuses a write to it.

const ORIGIN: readonly [number, number] = [0, 0];

function dist(p: readonly [number, number]): number {
  return Math.abs(p[0] - ORIGIN[0]) + Math.abs(p[1] - ORIGIN[1]);
}

function label(p: readonly [string, number]): string {
  return `${p[0]}=${p[1]}`;
}

function pairs(): (readonly [string, number])[] {
  return [
    ["a", 1],
    ["b", 2],
  ];
}

export function distance(x: number, y: number): number {
  const p: readonly [number, number] = [x, y];
  return dist(p);
}

export function labels(): string {
  return pairs().map(label).join(",");
}

export function plain(x: number): number {
  const p: [number, number] = [x, 1];
  return dist(p);
}
