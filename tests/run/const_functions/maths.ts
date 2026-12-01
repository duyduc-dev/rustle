// Functions of a file that is imported. `twice` is also a name of the file that
// imports this one.

export const twice = (items: number[]): number[] => items.map((n: number): number => n * 2);

export const clamp = (n: number, low: number = 0, high: number = 10): number =>
  Math.min(Math.max(n, low), high);

// With a type of its own, this stays a variable that holds a function.
export const negate: (n: number) => number = (n: number): number => -n;
