// `new Date(year, month, day, ...)`: the host's own Date reads the parts, in the
// local time zone, so a year from 0 to 99 means 1900 to 1999 as in JS.

function stamp(d: Date): string {
  return d.getFullYear() + "-" + d.getMonth() + "-" + d.getDate() + " " + d.getHours() + ":" + d.getMinutes() + ":" + d.getSeconds() + "." + d.getMilliseconds();
}

export function two(y: number, m: number): string {
  return stamp(new Date(y, m));
}

export function three(y: number, m: number, d: number): string {
  return stamp(new Date(y, m, d));
}

export function seven(y: number, m: number, d: number, h: number, mi: number, s: number, ms: number): string {
  return stamp(new Date(y, m, d, h, mi, s, ms));
}

export function rolls(): string {
  return stamp(new Date(2024, 12, 32, 25, 61, 61, 1001));
}

export function wholeNumbers(y: i32, m: i32): string {
  return stamp(new Date(y, m, 1));
}

export function invalid(y: number): number {
  return new Date(y, 0, 1).getTime();
}

export function days(y: number, m: number): number {
  const first = new Date(y, m, 1);
  const next = new Date(y, m + 1, 1);
  return Math.round((next.getTime() - first.getTime()) / 86400000);
}
