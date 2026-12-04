// A generic function written as `const name = <T>(...): R => ...`.

const first = <T>(items: T[]): T => items[0];

const pair = <A, B>(a: A, b: B): [A, B] => [a, b];

const mapAll = <T, U>(items: T[], f: (item: T) => U): U[] => items.map(f);

const biggest = <T extends number>(a: T, b: T): T => (a > b ? a : b);

export function run(n: number): string {
  const p = pair("k", n);
  const words = mapAll([n, n + 1], (x: number): string => `<${x}>`);
  return `${first([n, 2])}|${first(["a", "b"])}|${p[0]}${p[1]}|${words.join("")}|${biggest(n, 3)}`;
}
