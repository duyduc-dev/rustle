// `Map` and `Set`, which keep the order things were added in.

interface Item {
  id: i32;
}

class Tree {
  name: string;
  children: Map<i32, Tree> = new Map<i32, Tree>();
  constructor(name: string) {
    this.name = name;
  }
}

function shown(value: number | string | null): string {
  return value === null ? "none" : `${value}`;
}

function listed(map: Map<string, i32>): string {
  let out: string = `${map.size}:`;
  for (const key of map.keys()) {
    out += ` ${key}=${map.get(key) ?? -1}`;
  }
  return out;
}

export function basics(words: string): string {
  const counts: Map<string, i32> = new Map<string, i32>();
  for (const word of words.split(" ")) {
    counts.set(word, (counts.get(word) ?? 0) + 1);
  }
  const first: string = listed(counts);
  const removed: boolean = counts.delete("a");
  const again: boolean = counts.delete("a");
  counts.set("a", 100).set("zz", 1);
  let values: i32 = 0;
  for (const value of counts.values()) {
    values = values * 3 + value;
  }
  const had: boolean = counts.has("zz");
  const missing: i32 | null = counts.get("nowhere") ?? null;
  const second: string = listed(counts);
  counts.clear();
  return `${first} | ${removed} ${again} ${had} ${shown(missing)} ${values} | ${second} | ${counts.size} ${counts.has("zz")}`;
}

// As keys, `NaN` is itself and `-0` is `0`.
export function numbers(a: number, b: number): string {
  const map: Map<number, string> = new Map();
  map.set(a, "first");
  map.set(b, "second");
  map.set(0 / 0, "nan");
  map.set(-0, "zero");
  let keys: string = "";
  for (const key of map.keys()) {
    keys += `${key};`;
  }
  const set: Set<number> = new Set([a, b, a, 0 / 0, 0 / 0, 0, -0]);
  let seen: string = "";
  for (const value of set) {
    seen += `${1 / value};`;
  }
  return `${map.size} ${map.get(a) ?? "-"} ${map.get(b) ?? "-"} ${map.has(0)} ${keys} ${set.size} ${set.has(-0)} ${set.has(0 / 0)} ${seen}`;
}

export function identity(n: i32): string {
  const one: Item = { id: 1 };
  const other: Item = { id: 1 };
  const set: Set<Item> = new Set<Item>();
  set.add(one).add(other).add(one);
  const names: Map<Item, string> = new Map();
  names.set(one, "one");
  const flags: Set<boolean> = new Set([true, true]);
  const whole: Set<i32> = new Set<i32>();
  for (let i: i32 = 0; i < n; i++) {
    whole.add(i % 5);
  }
  return `${set.size} ${set.has(one)} ${set.has({ id: 1 })} ${names.get(one) ?? "-"} ${names.get(other) ?? "-"} ${set.delete(other)} ${set.size} ${flags.size} ${whole.size}`;
}

// A loop visits what is added while it runs, and not what is removed before it
// gets there.
export function changing(mode: i32): string {
  const set: Set<i32> = new Set<i32>();
  for (let i: i32 = 0; i < 20; i++) {
    set.add(i);
  }
  let seen: string = "";
  let steps: i32 = 0;
  for (const value of set) {
    seen += `${value} `;
    steps++;
    if (steps > 80) {
      break;
    }
    if (mode === 0 && value < 40) {
      set.add(value + 20);
    }
    if (mode === 1) {
      set.delete(value + 1);
      set.delete(value - 1);
    }
    if (mode === 2) {
      for (let i: i32 = 0; i <= value; i++) {
        set.delete(i);
      }
    }
    if (mode === 3 && value === 5) {
      set.clear();
      set.add(100);
      set.add(101);
    }
    if (mode === 4 && value < 30) {
      set.delete(value);
      set.add(value + 20);
    }
  }
  let left: string = "";
  set.forEach((value: i32): void => {
    left += `${value} `;
  });
  return `${seen}| ${set.size} | ${left}`;
}

// Many removals, so that the gaps are closed, between loops.
export function churn(rounds: i32): string {
  const map: Map<i32, i32> = new Map();
  let sum: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    map.set(round, round);
    if (round >= 10) {
      map.delete(round - 10);
    }
    if (round % 97 === 0) {
      for (const key of map.keys()) {
        sum = (sum * 7 + key) % 100003;
      }
    }
  }
  map.forEach((value: i32, key: i32): void => {
    sum = (sum + value * 3 + key) % 100003;
  });
  return `${map.size} ${sum} ${map.get(rounds - 1) ?? -1} ${map.get(rounds - 20) ?? -1}`;
}

let log: string = "";

function note(value: string): void {
  log += `<${value}>`;
}

function pair(value: string, key: i32): void {
  log += `(${value} ${key})`;
}

export function callbacks(n: i32): string {
  log = "";
  const names: Map<i32, string> = new Map<i32, string>();
  for (let i: i32 = 0; i < n; i++) {
    names.set(i, `n${i}`);
  }
  names.forEach(note);
  names.forEach(pair);
  const chosen: (value: string, key: i32) => void = n > 1 ? pair : (value: string, key: i32): void => note(value);
  names.forEach(chosen);
  names.forEach((value: string): void => {
    log += value;
  });
  const set: Set<string> = new Set(["x", "y"]);
  set.forEach(note);
  set.forEach((a: string, b: string): void => {
    log += a + b;
  });
  const maybe: Map<string, string | null> = new Map();
  maybe.set("null", null);
  const found: string | null = maybe.get("null") ?? null;
  const other: string = maybe.get("null") ?? "fallback";
  const present: Map<string, i32> | null = n > 0 ? new Map<string, i32>() : null;
  present?.set("k", n);
  const through: i32 = present?.get("k") ?? -1;
  return `${log} ${shown(found)} ${other} ${through} ${present?.size ?? -2}`;
}

export function trees(n: i32): string {
  const root: Tree = new Tree("root");
  let at: Tree = root;
  for (let i: i32 = 0; i < n; i++) {
    const child: Tree = new Tree(`c${i}`);
    at.children.set(i, child);
    at = child;
  }
  let depth: i32 = 0;
  let walk: Tree | null = root;
  while (walk !== null) {
    const here: Tree = walk;
    walk = here.children.get(depth) ?? null;
    depth++;
  }
  return `${depth} ${root.name} ${at.name}`;
}

export function printing(): void {
  const inner: Set<string> = new Set(["a", "b"]);
  const map: Map<string, Set<string>> = new Map();
  map.set("first", inner);
  map.set("again", inner);
  const items: Map<Item, number[]> = new Map();
  items.set({ id: 3 }, [1, 2]);
  console.log(map);
  console.log(inner, new Set<i32>(), new Map<i32, i32>(), items);
}

// A function that calls itself from a callback of a map.
export function deep(n: i32): i32 {
  const set: Set<string> = new Set(["only"]);
  let result: i32 = 0;
  set.forEach((value: string): void => {
    result = n > 0 ? deep(n - 1) + value.length : 0;
  });
  return result;
}

// Carries out a list of operations, each one character, on a map. A loop started
// by one operation carries out the next ones while it runs.
class Script {
  map: Map<i32, i32> = new Map<i32, i32>();
  at: i32 = 0;
  loops: i32 = 0;
  out: string = "";
  text: string;
  constructor(text: string) {
    this.text = text;
  }
  step(): void {
    const code: i32 = this.text.charCodeAt(this.at) | 0;
    this.at++;
    const op: i32 = code & 7;
    const key: i32 = code >> 3 & 31;
    if (op <= 1) {
      this.map.set(key, this.at);
    } else if (op === 2) {
      this.out += this.map.delete(key) ? "d" : "-";
    } else if (op === 3 && key === 0) {
      this.map.clear();
    } else if (op === 3) {
      for (let i: i32 = 0; i < key; i++) {
        this.map.delete(i);
      }
    } else if (op === 4) {
      this.out += `g${this.map.get(key) ?? -1} `;
    } else if (op === 5 && this.loops < 4) {
      this.loops++;
      for (const found of this.map.keys()) {
        this.out += `[${found}]`;
        if (this.at >= this.text.length) {
          break;
        }
        this.step();
      }
      this.loops--;
    } else if (op === 6) {
      for (let i: i32 = 0; i < 12; i++) {
        this.map.set(key + i * 32, i);
      }
    } else {
      this.out += `s${this.map.size} `;
    }
  }
}

export function script(text: string): string {
  const run: Script = new Script(text);
  while (run.at < text.length) {
    run.step();
  }
  run.map.forEach((value: i32, key: i32): void => {
    run.out += `${key}:${value} `;
  });
  return run.out;
}

