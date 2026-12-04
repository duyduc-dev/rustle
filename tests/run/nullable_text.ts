// A value that may be `null` or `undefined` as text: JS writes "null" or "undefined".

interface Opts {
  a?: number;
  b?: string;
}

export function optional(n: number): string {
  const o: Opts = n > 0 ? { a: n, b: "x" } : {};
  return `${o.a}|${o.b}`;
}

export function nulls(n: number): string {
  const v: number | null = n > 0 ? n : null;
  const s: string | null = n > 1 ? "s" : null;
  const b: boolean | null = n > 2 ? true : null;
  return `${v}|${s}|${b}` + " " + v + String(s);
}

export function chained(s: string): string {
  return s.at(0)?.toUpperCase() + s.slice(1);
}

export function both(n: number): string {
  const v: number | null | undefined = n === 0 ? null : n > 0 ? n : undefined;
  return `[${v}]`;
}
