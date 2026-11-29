// Unions of numbers, strings and booleans, and narrowing them. Every exported
// function here must give the same result in Node and in the Wasm build, or stop
// where noted.

type Pair = { first: number | string; flag: number | boolean; maybe: i32 | string | null };

function show(value: number | string | boolean): string {
  if (typeof value === "string") {
    return `s:${value}`;
  }
  if (typeof value === "boolean") {
    return `b:${value}`;
  }
  return `n:${value + 0.5}`;
}

function showMaybe(value: number | string | boolean | null): string {
  if (value === null) {
    return "null";
  }
  return show(value);
}

function pick(n: i32): number | string | boolean | null {
  if (n % 4 === 0) {
    return n / 2;
  }
  if (n % 4 === 1) {
    return `text ${n}`;
  }
  if (n % 4 === 2) {
    return n > 5;
  }
  return null;
}

function pickI32(n: i32): i32 | string {
  if (n % 2 === 0) {
    return n * 3;
  }
  return `odd ${n}`;
}

export function everyKind(n: i32): string {
  let out: string = "";
  for (let i: i32 = 0; i < n; i++) {
    out += showMaybe(pick(i)) + ";";
    const value: number | string | boolean | null = pick(i);
    out += `${typeof value === "number"}${typeof value === "string"}`;
    out += `${typeof value !== "boolean"}${"string" !== typeof value}`;
    out += `${value === null}${value !== null};`;
  }
  return out;
}

// Narrowing to a part of a union, which is passed on as a smaller union.
function two(value: number | string): string {
  return `<${value}>`;
}

export function partOfUnion(n: i32): string {
  const value: number | string | boolean | null = pick(n);
  if (value === null) {
    return "none";
  }
  if (typeof value !== "boolean") {
    const smaller: number | string = value;
    return two(value) + two(smaller) + `${value}`;
  }
  return `flag ${!value}`;
}

export function partKeepingNull(n: i32): string {
  const value: number | string | boolean | null = pick(n);
  if (typeof value !== "boolean") {
    const smaller: number | string | null = value;
    if (smaller !== null) {
      return two(smaller) + showMaybe(value);
    }
    return "null " + showMaybe(smaller);
  }
  return showMaybe(value);
}

export function onlyNullLeft(n: i32): string {
  const value: number | string | boolean | null = pick(n);
  if (typeof value !== "boolean" && typeof value !== "string") {
    const rest: number | null = value;
    return `${rest ?? -1}`;
  }
  return `${value}`;
}

// Into bigger unions.
export function widening(n: i32): string {
  const small: i32 | string = pickI32(n);
  const bigger: number | string = small;
  const biggest: number | string | boolean = bigger;
  const orNull: number | string | null = small;
  const fromNumber: number | string = n;
  const fromBoolean: number | boolean | null = n > 2;
  let maybeSmall: i32 | null = null;
  const stillNull: number | string | null = maybeSmall;
  if (n > 3) {
    maybeSmall = n;
  }
  const converted: number | string | null = maybeSmall;
  const asNumber: number | null = maybeSmall;
  const again: number | string | boolean | null = orNull;
  return `${bigger} ${biggest} ${orNull ?? "-"} ${fromNumber} ${fromBoolean ?? -1} ${stillNull ?? "x"} ${converted ?? "y"} ${asNumber ?? -1} ${showMaybe(again)} ${showMaybe(n)} ${showMaybe(null)}`;
}

export function fallbacks(n: i32): string {
  const value: number | string | boolean | null = pick(n);
  const a: number | string | boolean = value ?? "empty";
  const b: number | string | boolean = value ?? n;
  const c: number | string | boolean | null = value ?? null;
  const d: number | string | boolean | null = value ?? pick(n + 1);
  let number: number | null = null;
  if (n > 4) {
    number = n * 1.5;
  }
  const e: number | string = number ?? "missing";
  const small: i32 | null = maybeI32(n);
  const f: number | string = small ?? "none";
  const g: number | string | boolean = value ?? small ?? false;
  return `${show(a)} ${show(b)} ${showMaybe(c)} ${showMaybe(d)} ${e} ${f} ${show(g)}`;
}

function maybeI32(n: i32): i32 | null {
  if (n % 3 === 0) {
    return null;
  }
  return n;
}

export function assignments(n: i32): string {
  let value: i32 | string = "";
  let seen: string = `${value.length}`;
  value += "a";
  value += n;
  seen += value;
  value = n;
  value += 5;
  value++;
  value *= 2;
  value %= 7;
  value--;
  seen += ` ${value + 1}`;
  value = pickI32(n);
  seen += ` ${value}`;
  if (typeof value === "string") {
    value += "!";
    value = value.length;
  }
  value += 1;
  seen += ` ${value}`;
  let maybe: number | string | null = null;
  seen += `${maybe ?? "-"}`;
  maybe = 2;
  maybe /= 4;
  maybe += 1;
  return seen + ` ${maybe}`;
}

export function conditions(n: i32): string {
  const a: number | string | boolean | null = pick(n);
  const b: i32 | string = pickI32(n);
  let out: string = "";
  if (typeof a === "number" && a > 1) {
    out += `A${a * 2}`;
  }
  if (typeof a !== "number" || a > 1) {
    out += "B";
  } else {
    out += `C${a - 1}`;
  }
  if (typeof a === "string" || typeof a === "boolean") {
    out += `D${a}`;
  } else if (a !== null) {
    out += `E${a + 1}`;
  }
  if (!(typeof b === "string")) {
    out += `F${b + 1}`;
  } else {
    out += `G${b.slice(1)}`;
  }
  if (typeof b === "number" && typeof a === "number") {
    out += `H${a + b}`;
  }
  if (a === null || typeof a === "boolean") {
    return out + "I";
  }
  if (typeof a === "string") {
    return out + a.slice(0, 2);
  }
  return out + `J${a / 4}`;
}

export function comparisons(n: i32, word: string): string {
  const b: i32 | string = pickI32(n);
  if (typeof b === "string") {
    return `${b === word} ${b !== "odd 1"} ${b === "odd 3"}`;
  }
  return `${b === n} ${b > 4} ${b === 6}`;
}

// A loop forgets what it knew about what it assigns.
export function loops(n: i32): string {
  let value: number | string = 0;
  let out: string = "";
  while (typeof value === "number" && value < n) {
    out += `${value},`;
    value += 1;
    if (value === 7) {
      value = "seven";
    }
  }
  if (typeof value === "string") {
    out += value;
  } else {
    out += `end ${value}`;
  }
  for (let item: number | string = 0; typeof item === "number"; item = next(item, n)) {
    out += ` ${item * 10}`;
  }
  let count: i32 = 0;
  let current: i32 | string = n;
  while (typeof current !== "string") {
    count += current;
    if (current <= 0) {
      current = "done";
    } else {
      current -= 1;
    }
  }
  return `${out} ${count} ${current}`;
}

function next(item: number | string, limit: i32): number | string {
  if (typeof item === "number" && item < limit) {
    return item + 1;
  }
  return "stop";
}

class Cellar {
  value: number | string;
  flag: number | boolean;
  extra: i32 | string | null;

  constructor(value: number | string) {
    this.value = value;
    this.flag = false;
    this.extra = null;
  }

  describe(): string {
    const value: number | string = this.value;
    if (typeof value === "string") {
      return `[${value} ${this.flag}]`;
    }
    return `(${value * 2} ${this.flag})`;
  }
}

export function fields(n: i32): string {
  const box: Cellar = new Cellar(n);
  let out: string = box.describe();
  box.value = `v${n}`;
  box.flag = n + 0.5;
  out += box.describe();
  if (typeof box.value === "string" && typeof box.flag !== "boolean") {
    out += "typed";
  }
  box.extra = pickI32(n);
  const extra: i32 | string | null = box.extra;
  if (extra !== null && typeof extra === "number") {
    out += `${extra - 1}`;
  }
  out += `${box.extra ?? "none"}`;
  box.extra = null;
  out += `${box.extra ?? 99} ${box.value}`;
  const pair: Pair = { first: "x", flag: true, maybe: 3 };
  out += `${pair.first}${pair.flag}${pair.maybe ?? ""}`;
  pair.first = 4;
  pair.flag = 0;
  pair.maybe = "m";
  return out + `${pair.first}${pair.flag}${pair.maybe ?? ""}`;
}

export function arrays(n: i32): string {
  const items: (number | string)[] = [1, "two", n];
  const mixed: (i32 | string | boolean)[] = [n, "n", n > 2];
  const maybes: (number | boolean | null)[] = [null, 1.5, true, null];
  items.push("last");
  items[0] = `first ${items[0]}`;
  items.push(pickI32(n));
  const lengths: number[] = items.map((item: number | string): number => {
    if (typeof item === "string") {
      return item.length;
    }
    return item;
  });
  const labels: (i32 | string)[] = mixed.map((item: i32 | string | boolean, i: i32): i32 | string => {
    if (typeof item === "boolean") {
      return i;
    }
    return item;
  });
  const sum: number | string = items.reduce(
    (total: number | string, item: number | string): number | string => {
      if (typeof total === "number" && typeof item === "number") {
        return total + item;
      }
      return `${total}+${item}`;
    },
    0,
  );
  let out: string = `${sum}|`;
  for (let item of maybes) {
    if (item === null) {
      item = false;
    }
    out += `${item},`;
  }
  for (const length of lengths) {
    out += `${length};`;
  }
  for (const label of labels) {
    out += `${label}.`;
  }
  const popped: number | string = items.pop();
  return out + `${popped} ${items.length}`;
}

function same(value: number | string): number | string {
  return value;
}

export function closures(n: i32): string {
  let shared: number | string = n;
  const fixed: number | string | boolean | null = pick(n - n + 1);
  const read: () => string = (): string => `${shared}`;
  const flip: () => void = (): void => {
    const now: number | string = shared;
    if (typeof now === "number") {
      shared = `was ${now}`;
    } else {
      shared = now.length;
    }
  };
  let out: string = read();
  flip();
  out += read();
  // A closure assigns it, so it takes a copy to narrow. (Through `same`, because
  // TS wrongly believes that calling `flip` cannot have changed it.)
  const copy: number | string = same(shared);
  if (typeof copy === "string") {
    out += copy.slice(0, 3);
  }
  flip();
  out += read();
  let local: i32 | string = pickI32(n);
  if (typeof local === "number") {
    const later: () => string = (): string => {
      if (typeof local === "number") {
        return `${local + 1}`;
      }
      return local;
    };
    out += later();
    local = "changed";
    out += later();
  }
  if (fixed !== null && typeof fixed === "string") {
    const length: () => i32 = (): i32 => fixed.length;
    out += `${length()}`;
  }
  const make: (value: number | string) => (() => number | string) =
    (value: number | string): (() => number | string) => (): number | string => value;
  return out + `${make(n)()}${make("z")()}`;
}

// A union as a parameter that is changed.
function normalize(value: number | string, times: i32): number | string {
  for (let i: i32 = 0; i < times; i++) {
    if (typeof value === "number") {
      value = `${value}!`;
    } else {
      value = value.length;
    }
  }
  return value;
}

export function parameters(n: i32): string {
  return `${normalize(n, 0)} ${normalize(n, 1)} ${normalize(n, 2)} ${normalize("abc", 3)}`;
}

export function numberTexts(x: number): string {
  const a: number | string = x;
  const b: number | boolean = x;
  const c: number | boolean = x > 0;
  return `${a} ${b} ${c}`;
}

export function recursive(depth: i32): string {
  const result: i32 | string = countDown(depth);
  return `${result}`;
}

function countDown(depth: i32): i32 | string {
  if (depth === 0) {
    return "done";
  }
  const inner: i32 | string = countDown(depth - 1);
  if (typeof inner === "string") {
    return depth;
  }
  return inner + 1;
}

export function overflow(n: i32): string {
  let value: i32 | string = n;
  value += 2147483000; // stop: overflow
  return `${value}`;
}
