// Date setters: the host's own Date does the work, so rolling over, invalid
// values and the returned time are JavaScript's.

class Meeting {
  at: Date;
  constructor(ms: number) {
    this.at = new Date(ms);
  }
  later(days: number): number {
    this.at.setUTCDate(this.at.getUTCDate() + days);
    return this.at.getTime();
  }
}

export function utcSet(ms: number): string {
  const d = new Date(ms);
  d.setUTCFullYear(2000);
  d.setUTCMonth(13);
  d.setUTCDate(0);
  d.setUTCHours(25, 61, 61, 1001);
  return d.toISOString();
}

export function fullYear(ms: number, y: number, m: number, day: number): string {
  const d = new Date(ms);
  d.setUTCFullYear(y, m, day);
  return d.toISOString();
}

export function returnsTime(ms: number): string {
  const d = new Date(ms);
  const t = d.setUTCSeconds(30, 500);
  return t + "|" + d.getTime();
}

export function setTime(ms: number, to: number): number {
  const d = new Date(ms);
  d.setTime(to);
  return d.getTime();
}

export function addDays(ms: number, n: number): number {
  const d = new Date(ms);
  d.setUTCDate(d.getUTCDate() + n);
  return d.getTime();
}

export function aliasing(ms: number): number {
  const a = new Date(ms);
  const b = a;
  b.setUTCFullYear(1999);
  return a.getUTCFullYear();
}

export function localMidnight(ms: number): boolean {
  const d = new Date(ms);
  d.setHours(0, 0, 0, 0);
  return d.getHours() === 0 && d.getMinutes() === 0 && d.getSeconds() === 0 && d.getMilliseconds() === 0;
}

export function localParts(ms: number): number {
  const d = new Date(ms);
  d.setFullYear(2001);
  d.setMonth(5, 15);
  d.setDate(20);
  d.setMinutes(7);
  d.setSeconds(8);
  d.setMilliseconds(9);
  return d.getFullYear() * 10000 + (d.getMonth() + 1) * 100 + d.getDate() + d.getMinutes() + d.getSeconds() + d.getMilliseconds();
}

export function invalid(n: number): number {
  const d = new Date(0);
  return d.setUTCDate(n);
}

export function inClass(ms: number, days: number): number {
  return new Meeting(ms).later(days);
}
