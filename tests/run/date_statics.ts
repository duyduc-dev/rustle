// `Date.UTC` and `Date.parse`: the host's own, so every answer is JavaScript's.

export function utc(y: number, m: number, d: number, h: number, mi: number, s: number, ms: number): number {
  return Date.UTC(y, m, d, h, mi, s, ms);
}

export function utcShort(y: number, m: number): number {
  return Date.UTC(y, m) + Date.UTC(y);
}

export function utcRolls(): number {
  return Date.UTC(2024, 12, 32, 25, 61, 61, 1001);
}

export function parse(text: string): number {
  return Date.parse(text);
}

export function roundTrip(ms: number): boolean {
  return Date.parse(new Date(ms).toISOString()) === ms;
}

export function sameAsNew(text: string): boolean {
  const a = Date.parse(text);
  const b = new Date(text).getTime();
  return a === b || (a !== a && b !== b);
}

export function daysBetween(a: string, b: string): number {
  return (Date.parse(b) - Date.parse(a)) / 86400000;
}
