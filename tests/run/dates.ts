// Dates: the host's own Date does the work, so every answer must be JavaScript's.

class Event {
  at: Date;
  constructor(ms: number) {
    this.at = new Date(ms);
  }
  year(): number {
    return this.at.getUTCFullYear();
  }
}

function parts(d: Date): string {
  return [
    d.getUTCFullYear(),
    d.getUTCMonth(),
    d.getUTCDate(),
    d.getUTCDay(),
    d.getUTCHours(),
    d.getUTCMinutes(),
    d.getUTCSeconds(),
    d.getUTCMilliseconds(),
  ].join("-");
}

export function fromMs(ms: number): string {
  return parts(new Date(ms)) + "|" + new Date(ms).getTime();
}

export function fromText(text: string): string {
  const d = new Date(text);
  return parts(d) + "|" + d.getTime();
}

export function iso(ms: number): string {
  return new Date(ms).toISOString();
}

export function localMatches(ms: number): boolean {
  const d = new Date(ms);
  return d.getFullYear() >= 1969 && d.getMonth() < 12 && d.getHours() < 24 && d.getDay() < 7;
}

export function difference(a: number, b: number): number {
  return new Date(a).getTime() - new Date(b).getTime();
}

export function inClass(ms: number): number {
  return new Event(ms).year();
}

export function invalid(text: string): boolean {
  return Number.isNaN(new Date(text).getTime());
}

export function clock(): boolean {
  const before = Date.now();
  const made = new Date().getTime();
  return before > 1.6e12 && made >= before && made - before < 60000;
}
