// A generic function with a rest parameter.

function pipe<T>(x: T, ...fs: ((v: T) => T)[]): T {
  return fs.reduce((a, f) => f(a), x);
}

function collect<T>(...items: T[]): T[] {
  return items.slice();
}

function firstOf<T>(label: string, ...rest: T[]): string {
  return `${label}:${rest.length}`;
}

export function piped(n: number): number {
  return pipe(n, (x: number): number => x + 1, (x: number): number => x * 5);
}

export function piped0(n: number): number {
  return pipe(n);
}

export function texts(): string {
  return pipe("a", (s: string): string => s + "b").toUpperCase();
}

export function collected(): string {
  return collect(1, 2, 3).join("") + collect("x", "y").join("-") + collect<number>().length;
}

export function spread(): string {
  const more = [4, 5];
  return collect(1, ...more).join(",") + firstOf("n", true, false);
}
