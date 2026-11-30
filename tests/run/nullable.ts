// `T | null`. Where nothing stops the program, results must equal plain JS.
// Lines marked `stop:` are where the run test expects a stop message to point.

interface Node {
  value: i32;
  next: Node | null;
}

interface Maybe {
  n: number | null;
  s: string | null;
  list: i32[] | null;
}

function list(n: i32): Node | null {
  let head: Node | null = null;
  for (let i: i32 = n; i > 0; i--) {
    head = { value: i, next: head };
  }
  return head;
}

// ----- Narrowing -----

export function walk(n: i32): i32 {
  let sum: i32 = 0;
  let current: Node | null = list(n);
  while (current !== null) {
    sum += current.value;
    current = current.next;
  }
  return sum;
}

export function walkWithFor(n: i32): string {
  let text: string = "";
  for (let node: Node | null = list(n); node !== null; node = node.next) {
    if (node.value % 2 === 0) {
      continue;
    }
    text += node.value;
  }
  return text;
}

export function branches(pick: i32): string {
  const value: string | null = choose(pick);
  if (value === null) {
    return "none";
  } else {
    return `${value.length}:${value}`;
  }
}

function choose(pick: i32): string | null {
  if (pick === 0) {
    return null;
  }
  if (pick === 1) {
    return "";
  }
  return "text";
}

export function earlyExits(n: i32): i32 {
  let total: i32 = 0;
  for (let i: i32 = 0; i < n; i++) {
    const head: Node | null = list(i % 3);
    if (head === null) {
      continue;
    }
    total += head.value;
    const second: Node | null = head.next;
    if (!(second !== null)) {
      continue;
    }
    total += second.value * 10;
    if (total > 50) {
      break;
    }
  }
  return total;
}

export function shortCircuit(n: i32): string {
  const a: Node | null = list(n);
  const first: boolean = a !== null && a.value > 0;
  const second: boolean = a === null || a.next === null;
  let third: boolean = false;
  if (a === null || a.value > 100) {
    third = true;
  } else {
    third = a.value === 1;
  }
  const b: Node | null = list(n - 1);
  if (a !== null && b !== null) {
    return `${first} ${second} ${third} ${a.value + b.value}`;
  }
  return `${first} ${second} ${third}`;
}

export function narrowingByAssignment(start: i32): string {
  let x: number | null = null;
  if (start > 0) {
    x = start;
  } else {
    x = -start;
  }
  const sum: number = x + 1;
  let s: string | null = "a";
  s += "b";
  s += x;
  let k: i32 | null = start;
  k += 2;
  k *= 3;
  k++;
  x -= 1;
  x /= 2;
  return `${sum} ${s} ${k + 0} ${x + 0}`;
}

export function loopForgets(n: i32): i32 {
  let node: Node | null = list(n);
  let count: i32 = 0;
  if (node !== null) {
    while (count < 100) {
      if (node === null) {
        break;
      }
      count += node.value;
      node = node.next;
    }
  }
  return count;
}

export function refill(rounds: i32): i32 {
  let held: i32 | null = null;
  let total: i32 = 0;
  for (let i: i32 = 0; i < rounds; i++) {
    if (held === null) {
      held = i;
    } else {
      total += held;
      held = null;
    }
  }
  return total;
}

export function whileNull(n: i32): i32 {
  let found: Node | null = null;
  let tries: i32 = 0;
  while (found === null) {
    tries++;
    if (tries >= n) {
      found = { value: tries * 2, next: null };
    }
  }
  return found.value;
}

// ----- ?? -----

export function fallbacks(pick: i32): string {
  const log: string[] = [];
  const a: string | null = choose(pick);
  const b: string = a ?? note(log, "b");
  const c: string | null = a ?? choose(pick + 1);
  const d: string = a ?? choose(pick + 1) ?? note(log, "d");
  const e: string | null = a ?? null;
  return `${b}|${c ?? "-"}|${d}|${e ?? "-"}|${log.length}`;
}

function note(log: string[], text: string): string {
  log.push(text);
  return text;
}

export function numberFallbacks(pick: i32): number {
  const i: i32 | null = positive(pick);
  const n: number | null = i;
  const whole: i32 = i ?? -1;
  const half: number = positive(pick) ?? 0.5;
  const either: number = n ?? positive(pick - 2) ?? 9;
  const third: number | null = positive(pick - 1) ?? n;
  return whole * 1000 + (n ?? 0.5) + (positive(pick - 1) ?? 7) + half * 3 + either * 100 + (third ?? 11) * 10000;
}

function positive(value: i32): i32 | null {
  if (value > 0) {
    return value;
  }
  return null;
}

// ----- Comparing -----

export function comparisons(a: i32, b: i32): string {
  const x: i32 | null = positive(a);
  const y: i32 | null = positive(b);
  const n: number | null = y;
  const s: string | null = choose(a);
  return `${x === y} ${x !== y} ${x === n} ${x === b} ${b !== y} ${s === "text"} ${s !== ""} ${s === choose(b)}`;
}

export function notANumber(): string {
  const a: number | null = 0 / 0;
  const b: number | null = null;
  const c: number | null = null;
  return `${a === a} ${a === b} ${b === c} ${a !== null}`;
}

export function identity(): string {
  const a: Node = { value: 1, next: null };
  const twin: Node = { value: 1, next: null };
  const holder: Node = { value: 2, next: a };
  const nothing: Node | null = null;
  const next: Node | null = holder.next;
  let narrowed: string = "";
  if (next !== null) {
    narrowed = `${next === a} ${next !== twin}`;
  }
  return `${holder.next === a} ${holder.next === twin} ${a.next === nothing} ${holder.next !== null} ${narrowed}`;
}

// ----- Inside other data -----

export function containers(): string {
  const m: Maybe = { n: null, s: "x", list: null };
  const items: (i32 | null)[] = [1, null, 3];
  items.push(null);
  items[1] = 2;
  items[0] = null;
  let text: string = "";
  for (const item of items) {
    text += item ?? 0;
  }
  m.n = 4;
  m.list = [5, 6];
  const held: i32[] | null = m.list;
  if (held !== null) {
    held.push(7);
    held[0] += 1;
    for (const value of held) {
      text += value;
    }
    text += `/${held.length}/${held[held.length - 1]}`;
  }
  const n: number | null = m.n;
  const s: string | null = m.s;
  if (n !== null && s !== null) {
    text += `/${n * 2}${s.slice(0)}${s[0]}`;
  }
  return text;
}

class List {
  private head: Node | null = null;
  size: i32 = 0;

  push(value: i32): List {
    this.head = { value, next: this.head };
    this.size++;
    return this;
  }

  pop(): i32 | null {
    const first: Node | null = this.head;
    if (first === null) {
      return null;
    }
    this.head = first.next;
    this.size--;
    return first.value;
  }

  reverse(): void {
    let done: Node | null = null;
    let rest: Node | null = this.head;
    while (rest !== null) {
      const next: Node | null = rest.next;
      rest.next = done;
      done = rest;
      rest = next;
    }
    this.head = done;
  }

  show(): string {
    let text: string = "";
    let node: Node | null = this.head;
    while (node !== null) {
      text += `${node.value};`;
      node = node.next;
    }
    return text;
  }
}

export function linkedList(n: i32): string {
  const items: List = new List();
  for (let i: i32 = 0; i < n; i++) {
    items.push(i);
  }
  items.reverse();
  const first: i32 | null = items.pop();
  const second: i32 | null = items.pop();
  return `${first ?? -1} ${second ?? -1} ${items.size} ${items.show()}`;
}

// Names that mean something in Rust.
export function Some(None: i32): i32 {
  const Option: i32 | null = positive(None);
  return Option ?? 0;
}

// ----- Long chains and deep recursion -----

export function longList(n: i32): i32 {
  const head: Node | null = list(n);
  if (head === null) {
    return 0;
  }
  return head.value + n;
}

interface Chain {
  inner: Chain[];
  depth: i32;
}

export function longChainThroughArrays(n: i32): i32 {
  let top: Chain = { inner: [], depth: 0 };
  for (let i: i32 = 1; i < n; i++) {
    top = { inner: [top], depth: i };
  }
  return top.depth;
}

export function recursiveSum(n: i32): i32 {
  return sumList(list(n));
}

function sumList(node: Node | null): i32 {
  if (node === null) {
    return 0;
  }
  return node.value + sumList(node.next);
}

export function countDown(n: i32): i32 { // stop: numbers
  if (n === 0) {
    return 0;
  }
  return countDown(n - 1) + 1;
}

// Each call takes little memory, so either our stack check or the engine's own
// limit may come first.
export function describe(n: i32): i32 {
  const label: string = `${n}`;
  if (n === 0) {
    return 0;
  }
  return describe(n - 1) + label.length;
}

class Walker {
  steps: i32 = 0;

  even(n: i32): boolean { // stop: methods
    this.steps++;
    if (n === 0) {
      return true;
    }
    return this.odd(n - 1);
  }

  odd(n: i32): boolean { // stop: mutual
    const label: string = "odd";
    if (n === 0) {
      return label !== "odd";
    }
    return this.even(n - 1);
  }
}

export function mutual(n: i32): boolean {
  return new Walker().even(n);
}

export function missing(n: i32): i32 {
  const items: (Node | null)[] = [list(n)];
  const first: Node | null = items[n]; // stop: index
  if (first === null) {
    return 0;
  }
  return first.value;
}
