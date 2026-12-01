// `export const name = (...): T => ...` declares a function.

import { clamp, negate, twice as doubled } from "./const_functions/maths.ts";

let calls = 0;

export const twice = (n: number): number => n * 2;

export const greet = (name: string = "world", mark?: string): string => {
  calls++;
  return `hello ${name}${mark ?? "!"}`;
};

// It may call itself, and a function written further down.
export const factorial = (n: i32): number => (n <= 1 ? 1 : n * factorial(n - 1));

export const parity = (n: i32): string => (isEven(n) ? "even" : "odd");

export const isEven = (n: i32): boolean => (n === 0 ? true : isOdd(n - 1)),
  isOdd = (n: i32): boolean => (n === 0 ? false : isEven(n - 1));

// Used by a value at the top of the file, after its declaration.
const start = twice(21);
const greeting = greet("top");

export const first = (): string => `${start} ${greeting} ${next(start)}`;

// Declared after values that call something, and used by another function.
export const next = (n: number): number => twice(n) + 1;

export const log = (words: string[]): void => {
  for (const word of words) console.log(word, calls);
};

export const count = (): void => console.log(calls >= 0 ? "counted" : "never");

// Passed by name, kept in variables and made inside one another.
export const passing = (n: i32): string => {
  const items = [n, n + 1, 20];
  const one = twice;
  const made = items.map(twice);
  const kept: ((n: number) => number)[] = [one, negate, twice];
  const adder = (by: number): ((n: number) => number) => (m: number): number => m + by + one(by);
  return `${made.join()} ${doubled(items).join()} ${kept.map((f: (n: number) => number): number => f(n)).join()} ${adder(n)(1)}`;
};

export const limits = (n: number): string => `${clamp(n)} ${clamp(n, 2)} ${clamp(n, -2, 2)} ${negate(n)}`;

export const maybe = (n: number | null): number | null => (n === null ? null : twice(n));

export const half = (items: number[]): void => {
  for (let i = 0; i < items.length; i++) items[i] /= 2;
};

// An ordinary function calls them too.
export function mixed(n: i32): string {
  return `${parity(n)} ${factorial(n)} ${greet()} ${greet("you", "?")}`;
}

export const deep = (n: i32): i32 => (n === 0 ? 0 : deep(n - 1) + 1);

export const bad = (items: number[], at: i32): number => {
  return items[at]; // stop: bad
};
