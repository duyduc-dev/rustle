// `Object.assign({}, a, b)`, which is `{ ...a, ...b }`.

interface Point {
  x: number;
  y: number;
}

interface Config {
  name: string;
  size: number;
  verbose: boolean;
}

const DEFAULTS: Config = { name: "default", size: 10, verbose: false };

function describe(c: Config): string {
  return c.name + ":" + c.size + ":" + c.verbose;
}

export function copy(x: number, y: number): number {
  const p: Point = { x, y };
  const q: Point = Object.assign({}, p);
  q.x = 100;
  return p.x * 1000 + q.x + q.y;
}

export function merged(size: number): string {
  const c: Config = Object.assign({}, DEFAULTS, { size });
  return describe(c) + "/" + describe(DEFAULTS);
}

export function layered(name: string): string {
  const first: Config = Object.assign({}, DEFAULTS, { name }, { verbose: true });
  return describe(first);
}

export function later(): string {
  const base: Point = { x: 1, y: 2 };
  const moved: Point = Object.assign({}, base, { x: 9 }, { y: base.y + 1 });
  return moved.x + "," + moved.y;
}
