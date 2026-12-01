// Arrays passed to and returned by exports. As in JavaScript, the caller sees
// what a function does to its array, and gets that very array if it is returned.

export function total(values: number[]): number { // stop: total
  let sum: number = 0;
  for (const value of values) sum += value;
  return sum;
}

export function negate(values: number[]): void {
  for (let i: i32 = 0; i < values.length; i++) values[i] = -values[i];
}

export function scaled(values: number[], by: number): number[] {
  return values.map((value: number): number => value * by);
}

// Changes the array and hands the same one back.
export function itself(values: i32[]): i32[] {
  if (values.length > 0) values[0] += 1;
  const again: i32[] = values;
  return again;
}

export function pick(a: number[], b: number[], first: boolean): number[] {
  a.push(1);
  return first ? a : b;
}

export function reshape(values: number[]): i32 {
  values.sort((a: number, b: number): number => a - b);
  values.reverse();
  values.splice(1, 1);
  values.unshift(100);
  values.push(200);
  values.push(300);
  return values.length;
}

export function shorten(values: string[]): string {
  values.pop();
  values.shift();
  return values.join("|");
}

export function empty(values: number[]): number[] {
  values.splice(0, values.length);
  return [];
}

// Both may be one array.
export function both(a: number[], b: number[]): string {
  a.push(7);
  b.push(8);
  console.log(a, b);
  return `${a.join()} / ${b.join()}`;
}

export function three(a: string[], b: string[], c: string[]): string[] {
  a.push("a");
  b.push("b");
  c.push("c");
  return b;
}

export function mixed(whole: i32[], other: number[]): number {
  whole.push(whole.length);
  other.push(0.5);
  return total(other) + whole.length;
}

export function flip(flags: boolean[]): boolean[] {
  for (let i: i32 = 0; i < flags.length; i++) flags[i] = !flags[i];
  return flags.slice(1);
}

export function shout(words: string[]): void { // stop: shout
  for (let i: i32 = 0; i < words.length; i++) words[i] = words[i].toUpperCase();
}

export function made(n: i32): string[] {
  const words: string[] = [];
  for (let i: i32 = 0; i < n; i++) words.push(`#${i}`);
  return words;
}

// A closure that is gone when the call ends keeps nothing.
export function through(values: number[]): number {
  const first: () => number = (): number => values[0];
  values[0] = values[0] + 1;
  return first();
}

// Strings go to JavaScript all at once, long ones in pieces.
export function stretched(sizes: i32[]): string[] {
  return sizes.map((size: i32): string => "ab\u{1F600}".repeat(size));
}

export function swapped(words: string[]): string[] {
  words.reverse();
  return words;
}

let saved: number[] = [1, 2];

export function copied(values: number[]): number[] {
  saved = values.slice();
  return saved.slice();
}

export function keep(values: number[]): void { saved = values; } // stop: keep

export function hand(): number[] { return saved; } // stop: hand

let later: () => number = (): number => 0;

export function capture(values: number[]): void { later = (): number => values[0]; } // stop: capture
