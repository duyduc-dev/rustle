// Destructuring arrays, defaults in a pattern, and patterns without a type.

interface Options {
  size?: i32;
  label?: string;
  tags: string[];
  next: Options | null;
}

let seen: string = "";

function note(value: i32): i32 {
  seen += `<${value}>`;
  return value;
}

function options(n: i32): Options {
  const made: Options = { tags: ["a", "b", "c"].slice(0, n), next: null };
  if (n > 1) made.size = n * 10;
  if (n > 2) made.label = "big";
  return made;
}

function described({ size = note(1), label = "plain", tags }: Options): string {
  return `${label}:${size}:${tags.join()}`;
}

export function objects(n: i32): string {
  seen = "";
  const given = options(n);
  const { size = 5, label: name = "none", tags } = given;
  const { length } = tags;
  return `${size} ${name} ${length} ${described(given)} ${described(options(0))} ${seen}`;
}

export function arrays(n: i32): string {
  const items: i32[] = [n, n + 1, n + 2, n + 3];
  const [first, second] = items;
  const [, , third] = items;
  const [head, ...tail] = items;
  tail.push(99);
  const [a, b, c, d, ...none] = items;
  const [x, y] = [second, first];
  const words = "one two three".split(" ");
  const [one, two = "?", ...others] = words;
  return `${first} ${second} ${third} ${head} ${tail.join()} ${a + b + c + d} ${none.length} ${x} ${y} ${one} ${two} ${others.join()} ${items.length}`;
}

export function defaults(n: i32): string {
  seen = "";
  const both: i32[] = [7, 8];
  const items = both.slice(0, n);
  const [first = note(100), second = first + 1, third = note(second)] = items;
  const letters: string[] = [];
  const [only = "empty"] = letters;
  return `${first} ${second} ${third} ${only} ${seen}`;
}

export function parameters(n: i32): string {
  const sum = ([a, b = 10]: i32[]): i32 => a + b;
  const rows: i32[][] = [[n], [n, 1], [n, 2, 3]];
  const sums = rows.map(([a, b = 0]) => a + b);
  let out = `${sum([n])} ${sum([n, 2])} ${sums.join()}`;
  for (const { size = -1, tags: kept } of [options(n), options(0)]) out += ` ${size}/${kept.length}`;
  return out;
}

export function short(n: i32): i32 {
  const both: i32[] = [1, 2];
  const items = both.slice(0, n);
  const [first, second] = items; // stop: short
  return first + second;
}
