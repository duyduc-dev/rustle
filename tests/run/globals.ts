// Variables at the top of the file keep their values between calls.

interface Item {
  id: i32;
  name: string;
}

class Counter {
  count: i32 = 0;
  bump(): i32 {
    this.count++;
    return this.count;
  }
}

const STEP: i32 = 3;
const LIMIT: i32 = STEP * 10;
let total: i32 = 0;
let text: string = "";
let ratio: number = LIMIT / 4;
const items: Item[] = [];
const counter: Counter = new Counter();
let current: Item | null = null;
let mixed: number | string = 1;
const double: (x: i32) => i32 = (x: i32): i32 => x * 2;
let action: () => void = (): void => {
  total += STEP;
};
// An initial value may call a function, which may use earlier variables.
const started: string = describe("start");
const seen: string[] = [started, `${LIMIT}`];

function describe(label: string): string {
  return `${label} ${total} ${STEP}`;
}

export function add(n: i32): i32 {
  total += n;
  total++;
  total -= 1;
  return total;
}

export function write(more: string): string {
  text += more;
  text += total;
  return text;
}

export function numbers(x: number): number {
  ratio *= 2;
  ratio += x;
  ratio /= 3;
  return ratio;
}

export function list(id: i32, name: string): string {
  items.push({ id: id, name: name });
  items[0].id += 1;
  items[0] = { id: items[0].id, name: items[0].name + "!" };
  let all: string = "";
  for (const item of items) {
    all += `${item.id}:${item.name} `;
  }
  return all;
}

export function objects(): i32 {
  counter.count += STEP;
  return counter.bump() + counter.bump();
}

export function choose(id: i32): string {
  current = items.find((item: Item): boolean => item.id === id) ?? null;
  const found: Item | null = current;
  if (found === null) {
    return "none";
  }
  return found.name;
}

export function either(n: i32): string {
  if (n > 0) {
    mixed = "yes".repeat(n % 4);
  } else {
    mixed = n;
  }
  const value: number | string = mixed;
  return typeof value === "string" ? value : `${value}`;
}

export function callIt(n: i32): i32 {
  action();
  action = (): void => {
    total += n;
  };
  action();
  return double(total) + double(n);
}

// A local variable hides the one at the top.
export function hidden(total: i32): i32 {
  let text: i32 = total + 1;
  text += STEP;
  return text;
}

// Reading the variable happens before the call that changes it.
function raise(): i32 {
  total += 100;
  return 1;
}

export function order(): i32 {
  total += raise();
  return total;
}

export function looping(n: i32): i32 {
  for (total = 0; total < n; total++) {
    const STEP: i32 = 1;
    items.push({ id: STEP, name: "loop" });
  }
  return total + items.length;
}

export function arrows(n: i32): i32 {
  const values: i32[] = [1, 2, 3];
  values.forEach((v: i32): void => {
    total += v * n;
  });
  return total;
}

export function startedWith(): string {
  console.log(seen, counter, ratio > 0);
  return started + seen.join(",");
}

const START: i32 = 5;

// A field's first value can read a variable of the top level, with a
// constructor or without one.
class Tally {
  count: i32 = START;
  next: () => i32 = (): i32 => START + 1;
}

class Named {
  size: i32 = START * 2;
  constructor(readonly_: i32) {
    this.size += readonly_;
  }
}

export function fields(n: i32): string {
  const tally: Tally = new Tally();
  return `${tally.count} ${tally.next()} ${new Named(n).size}`;
}

