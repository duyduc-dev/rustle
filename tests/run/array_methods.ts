// The array methods added in M9c. Results are text, so that one call checks many.

interface Item {
  id: i32;
  rank: i32;
}

function numbers(list: number[]): string {
  let all: string = `${list.length}`;
  for (const n of list) {
    all += ` ${n}`;
  }
  return all;
}

function shown(value: number | string | null): string {
  return value === null ? "null" : `${value}`;
}

// A list with few different values, `NaN` and `-0` among them.
function mixed(seed: i32, length: i32): number[] {
  const pool: number[] = [0, -0, 1, 2, 3, 2.5, -1, 0 / 0, 1 / 0, -1 / 0, 100];
  const list: number[] = [];
  let at: i32 = seed;
  for (let i: i32 = 0; i < length; i++) {
    at = (at * 31 + 7) % 1009;
    list.push(pool[at % pool.length]);
  }
  return list;
}

export function search(seed: i32, length: i32, wanted: number, from: number): string {
  const list: number[] = mixed(seed, length);
  return `${list.indexOf(wanted)} ${list.includes(wanted)} ${list.indexOf(wanted, from)} ${list.includes(wanted, from)}`;
}

export function searchOthers(text: string, from: i32): string {
  const words: string[] = text.split(" ");
  const maybe: (string | null)[] = ["a", null, "b", null];
  const counts: i32[] = [3, 1, 3];
  const flags: boolean[] = [false, true];
  return `${words.indexOf("b")} ${words.includes("b", from)} ${maybe.indexOf(null, from)} ${maybe.includes("b")} ${counts.indexOf(3, from)} ${flags.indexOf(true, from)}`;
}

export function identity(): string {
  const a: Item = { id: 1, rank: 0 };
  const b: Item = { id: 1, rank: 0 };
  const items: Item[] = [a, b, a];
  const some: (Item | null)[] = [null, b];
  return `${items.indexOf(b)} ${items.indexOf(a, 1)} ${items.includes({ id: 1, rank: 0 })} ${some.indexOf(b)} ${some.indexOf(a)} ${some.includes(null)}`;
}

export function joining(seed: i32, length: i32, separator: string): string {
  const list: number[] = mixed(seed, length);
  const maybe: (i32 | null)[] = [1, null, 3, null];
  const empty: string[] = [];
  const words: string[] = ["a", "", "😀"];
  const flags: boolean[] = [true, false];
  return `[${list.join()}][${list.join(separator)}][${maybe.join(separator)}][${empty.join(separator)}][${words.join(separator)}][${flags.join("")}][${[7].join(separator)}]`;
}

export function slicing(length: i32, start: number, end: number): string {
  const list: number[] = mixed(1, length);
  const part: number[] = list.slice(start, end);
  const rest: number[] = list.slice(start);
  const copy: number[] = list.slice();
  copy.push(9);
  return `${numbers(part)} | ${numbers(rest)} | ${numbers(copy)} | ${numbers(list)}`;
}

export function joinedUp(n: i32): string {
  const a: number[] = mixed(n, n);
  const b: number[] = mixed(n + 1, 3);
  const none: number[] = [];
  const all: number[] = a.concat(b, none, a, [n]);
  const alone: number[] = a.concat();
  alone.push(1);
  return `${numbers(all)} | ${numbers(alone)} | ${numbers(a)}`;
}

export function reversing(n: i32): string {
  const list: number[] = mixed(n, n);
  const same: number[] = list.reverse();
  same.push(42);
  return `${numbers(list)} | ${numbers(list.slice().reverse())}`;
}

export function finding(seed: i32, length: i32, above: number): string {
  const list: number[] = mixed(seed, length);
  const found: number | null = list.find((n: number): boolean => n > above) ?? null;
  const late: number | null = list.find((n: number, at: i32): boolean => at > 2 && n < above) ?? null;
  const none: number | null = list.find((n: number): boolean => n > 1000000) ?? null;
  const missing: number = none ?? -5;
  return `${shown(found)} ${shown(late)} ${missing}`;
}

function isB(word: string | null): boolean {
  return word === "b";
}

export function findingOthers(wanted: i32): string {
  const items: Item[] = [{ id: 1, rank: 5 }, { id: 2, rank: 6 }];
  const item: Item | null = items.find((i: Item): boolean => i.id === wanted) ?? null;
  const maybe: (string | null)[] = [null, "a", "b"];
  const nothing: string | null = maybe.find((w: string | null): boolean => w === null) ?? null;
  const named: string | null = maybe.find(isB) ?? null;
  const test: (w: string | null) => boolean = wanted > 1 ? isB : (w: string | null): boolean => w !== null;
  const chosen: string | null = maybe.find(test) ?? null;
  const rank: i32 = item === null ? -1 : item.rank;
  const union: number | string | null = items.length > wanted ? "many" : items.map((i: Item): i32 => i.id).find((n: i32): boolean => n === wanted) ?? null;
  return `${rank} ${shown(nothing)} ${shown(named)} ${shown(chosen)} ${shown(union)}`;
}

// `NaN` cannot be put in order, and a comparison that tries gives an order that
// differs from engine to engine. `a - b` is `NaN` for two infinities too.
function orderable(seed: i32, length: i32): number[] {
  return mixed(seed, length).filter((n: number): boolean => n === n);
}

function ascending(a: number, b: number): i32 {
  return a < b ? -1 : a > b ? 1 : 0;
}

export function sorting(seed: i32, length: i32): string {
  const up: number[] = orderable(seed, length).sort(ascending);
  const down: number[] = orderable(seed, length);
  const same: number[] = down.sort((a: number, b: number): number => ascending(b, a));
  same.push(7);
  return `${numbers(up)} | ${numbers(down)}`;
}

// Items that compare as equal keep their order.
export function stable(seed: i32, length: i32): string {
  const items: Item[] = [];
  let at: i32 = seed;
  for (let i: i32 = 0; i < length; i++) {
    at = (at * 31 + 7) % 1009;
    items.push({ id: i, rank: at % 5 });
  }
  items.sort((a: Item, b: Item): i32 => a.rank - b.rank);
  return items.map((item: Item): string => `${item.rank}:${item.id}`).join(" ");
}

function backwards(a: string, b: string): i32 {
  return a < b ? 1 : a > b ? -1 : 0;
}

export function sortingText(text: string): string {
  const words: string[] = text.split(" ");
  const sorted: string[] = words.slice().sort(backwards);
  const order: (a: string, b: string) => number = (a: string, b: string): number => a.length - b.length;
  words.sort(order);
  return `${sorted.join(",")} | ${words.join(",")}`;
}

// The comparison sees the array as it was, and what it adds stays at the end.
export function changedWhileSorting(shorten: boolean): string {
  const list: number[] = [5, 3, 9, 1, 7];
  let seen: i32 = 0;
  let first: boolean = true;
  list.sort((a: number, b: number): number => {
    if (first) {
      first = false;
      seen = list.length;
      if (shorten) {
        list.pop();
        list.pop();
      } else {
        list.push(0);
      }
    }
    return a - b;
  });
  return `${seen} ${numbers(list)}`;
}

// A comparison may sort again.
export function sortInside(n: i32): string {
  const outer: number[] = orderable(n, 8);
  const inner: number[] = orderable(n + 1, 8);
  outer.sort((a: number, b: number): number => {
    inner.sort(ascending);
    return ascending(a, b);
  });
  return `${numbers(outer)} | ${numbers(inner)}`;
}

export function sumOfLargest(length: i32, count: i32): number {
  return mixed(3, length)
    .filter((n: number): boolean => n > -1000 && n < 1000)
    .sort((a: number, b: number): number => b - a)
    .slice(0, count)
    .reduce((total: number, n: number): number => total + n, 0);
}

// An inconsistent comparison gives some order, but must not lose or add items.
export function nonsense(seed: i32, length: i32): number {
  const list: number[] = [];
  for (let i: i32 = 0; i < length; i++) {
    list.push(i);
  }
  let at: i32 = seed;
  list.sort((a: number, b: number): i32 => {
    at = (at * 31 + 7) % 1009;
    return at % 3 - 1;
  });
  list.sort((a: number, b: number): number => 0 / 0);
  return list.reduce((total: number, n: number): number => total + n, 0) + list.length / 1000000;
}

export function findShortened(n: i32): i32 {
  const list: i32[] = [1, 2, 3, 4];
  const found: i32 | null = list.find((x: i32): boolean => {
    if (x === n) {
      list.pop();
      list.pop();
      list.pop();
    }
    return false;
  }) ?? null;
  return list.length;
}

export function splicing(length: i32, start: number, count: number): string {
  const list: number[] = mixed(2, length);
  const taken: number[] = list.splice(start, count);
  const rest: number[] = list.slice();
  const swapped: number[] = rest.splice(start, count, 70, 80);
  const tail: number[] = rest.splice(start);
  return `${numbers(taken)} | ${numbers(list)} | ${numbers(swapped)} | ${numbers(tail)} | ${numbers(rest)}`;
}

export function ends(length: i32, rounds: i32): string {
  const queue: i32[] = [];
  let out: string = "";
  for (let i: i32 = 0; i < length; i++) {
    queue.push(i);
    const size: i32 = queue.unshift(-i);
    out += `${size} `;
  }
  for (let i: i32 = 0; i < rounds; i++) {
    queue.shift();
    if (queue.length > 0) {
      out += `${queue.shift()} `;
    }
  }
  // The receiver is read first, then what the arguments do to it counts.
  queue.unshift(queue.length);
  queue.splice(queue.pop() - queue.length, 0, queue.shift());
  return `${out}| ${queue.join()}`;
}

export function shifted(n: i32): i32 {
  const list: i32[] = [n];
  list.shift();
  list.shift();
  if (n > 0) {
    list.push(n);
  }
  return list.shift();
}

export function atEnds(length: i32, a: number, from: number): string {
  const list: number[] = mixed(4, length);
  const maybe: (string | null)[] = ["x", null, "y"];
  const words: string[] = ["p", "q"];
  const found: number | null = list.at(a) ?? null;
  const other: number = list.at(a) ?? -7;
  const held: string | null = maybe.at(a) ?? null;
  const word: string = maybe.at(a) ?? "fallback";
  const last: string = words.at(-1) ?? words[0];
  return `${shown(found)} ${other} ${shown(held)} ${word} ${last} ${list.lastIndexOf(2)} ${list.lastIndexOf(2, from)} ${maybe.lastIndexOf(null, from)}`;
}

export function flattened(n: i32): string {
  const grid: number[][] = [];
  for (let i: i32 = 0; i < n; i++) {
    grid.push(mixed(i, i % 3));
  }
  const flat: number[] = grid.flat();
  flat.push(5);
  const deeper: i32[][][] = [[[1], [2, 3]], [], [[4]]];
  const once: i32[][] = deeper.flat();
  return `${numbers(flat)} | ${grid.length} | ${once.length} ${once.flat().join()}`;
}
