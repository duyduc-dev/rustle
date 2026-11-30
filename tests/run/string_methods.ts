// Every method of strings. Results are text, so that one call checks many.

export function search(s: string, find: string): string {
  return `${s.indexOf(find)} ${s.includes(find)} ${s.startsWith(find)} ${s.endsWith(find)}`;
}

export function searchAt(s: string, find: string, at: number): string {
  return `${s.indexOf(find, at)} ${s.includes(find, at)} ${s.startsWith(find, at)} ${s.endsWith(find, at)}`;
}

export function split(s: string, separator: string): string {
  const parts: string[] = s.split(separator);
  let all: string = `${parts.length}`;
  for (const part of parts) {
    all += `[${part}]`;
  }
  return all;
}

export function trimming(s: string): string {
  return `[${s.trim()}][${s.trimStart()}][${s.trimEnd()}]`;
}

export function upper(s: string): string {
  return s.toUpperCase();
}

export function lower(s: string): string {
  return s.toLowerCase();
}

export function replace(s: string, find: string, put: string): string {
  return s.replace(find, put);
}

export function replaceAll(s: string, find: string, put: string): string {
  return s.replaceAll(find, put);
}

export function repeat(s: string, count: number): string {
  return s.repeat(count);
}

export function pad(s: string, length: number): string {
  return `[${s.padStart(length)}][${s.padEnd(length)}]`;
}

export function padWith(s: string, length: number, fill: string): string {
  return `[${s.padStart(length, fill)}][${s.padEnd(length, fill)}]`;
}

export function code(s: string, at: number): number {
  return s.charCodeAt(at);
}

export function order(a: string, b: string): string {
  return `${a < b} ${a <= b} ${a > b} ${a >= b} ${a < "m"} ${"m" <= b}`;
}

// A method works on whatever gives a string.
export function chained(s: string, n: i32): string {
  const words: string[] = s.trim().toLowerCase().split(" ");
  const kept: string[] = words.filter((word: string): boolean => word.length > n);
  return kept
    .map((word: string): string => word[0].toUpperCase() + word.slice(1))
    .reduce((all: string, word: string): string => all === "" ? word : `${all}, ${word}`, "");
}

export function narrowed(n: i32): string {
  const value: string | number = n > 0 ? "yes".repeat(n) : n;
  return typeof value === "string" ? value.toUpperCase() : `${value}`;
}

export function parts(s: string, a: number, b: number): string {
  return `[${s.charAt(a)}][${s.at(a) ?? "none"}][${s.at(b) ?? "none"}][${s.substring(a, b)}][${s.substring(a)}]`;
}

export function lastFound(s: string, find: string, from: number): string {
  return `${s.lastIndexOf(find)} ${s.lastIndexOf(find, from)}`;
}

export function atOrNull(s: string, at: i32): string {
  const unit: string | null = s.at(at) ?? null;
  return unit === null ? "null" : unit + unit;
}
