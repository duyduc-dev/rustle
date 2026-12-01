// `...name: T[]` as the last parameter of a function, method or constructor.

let seen: string = "";

function tell(value: i32): i32 {
  seen += `<${value}>`;
  return value;
}

function sum(first: number, ...rest: number[]): number {
  let total = first;
  for (const value of rest) total += value;
  return total + rest.length * 1000;
}

function join(separator: string, ...parts: string[]): string {
  return parts.join(separator);
}

function count(...items: i32[]): i32 {
  items.push(7);
  return items.length;
}

function longest(...words: string[]): string {
  let best = "";
  for (const word of words) if (word.length > best.length) best = word;
  return best;
}

class Log {
  lines: string[] = [];
  static made: i32 = 0;
  constructor(first: string, ...more: string[]) {
    this.lines.push(first, ...more);
    Log.made += more.length;
  }
  add(prefix: string, ...texts: string[]): i32 {
    for (const text of texts) this.lines.push(prefix + text);
    return this.lines.length;
  }
  static total(...counts: i32[]): i32 {
    let all: i32 = Log.made;
    for (const c of counts) all += c;
    return all;
  }
}

export function calls(n: i32): string {
  seen = "";
  const list: i32[] = [];
  const numbers: number[] = [];
  for (let i: i32 = 0; i < n; i++) {
    list.push(i * 3);
    numbers.push(i * 3 + 0.5);
  }
  const a = sum(1);
  const b = sum(1, 2);
  const c = sum(1, tell(2), tell(3), tell(n));
  const d = sum(0.5, ...numbers);
  const e = sum(2, ...numbers, 10, ...numbers);
  const f = count();
  const g = count(...list, ...list);
  const own = list;
  const h = count(...own);
  own.push(1);
  return `${a} ${b} ${c} ${d} ${e} ${f} ${g} ${h} ${own.length} ${seen}`;
}

export function texts(n: i32): string {
  const words = ["pear", "fig"];
  const log = new Log("start", ...words);
  const more = log.add("-", "a", ...words, `n${n}`);
  const none = log.add("+");
  return `${join(",")}|${join("/", "a")}|${join(" ", ...words, "kiwi")}|${longest()}|${longest(...words, "banana")}|${more} ${none} ${log.lines.join()} ${Log.total()} ${Log.total(1, 2, n)}`;
}
