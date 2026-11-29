// Closures, function values and array methods. Every exported function here must
// give the same result in Node and in the Wasm build, or stop where noted.

interface Handlers {
  one: (x: i32) => i32;
  two: ((x: i32) => i32) | null;
  many: ((x: i32) => i32)[];
}

function increment(x: i32): i32 {
  return x + 1;
}

function square(x: i32): i32 {
  return x * x;
}

function compose(f: (x: i32) => i32, g: (x: i32) => i32): (x: i32) => i32 {
  return (x: i32): i32 => g(f(x));
}

function range(length: i32): i32[] {
  const result: i32[] = [];
  for (let i: i32 = 0; i < length; i++) {
    result.push(i);
  }
  return result;
}

function digits(values: i32[]): number {
  return values.reduce((total: number, value: i32): number => total * 100 + value, 0);
}

export function functionValues(x: i32): i32 {
  const both: (x: i32) => i32 = compose(increment, square);
  const stored: Handlers = { one: square, two: null, many: [increment, square, both] };
  let result: i32 = stored.one(x) + stored.many[2](x);
  const two: ((x: i32) => i32) | null = stored.two;
  if (two === null) {
    result += 1000;
  }
  stored.two = (y: i32): i32 => y - x;
  const again: ((x: i32) => i32) | null = stored.two;
  if (again !== null) {
    result += again(100);
  }
  for (const f of stored.many) {
    result = result % 10000 + f(x);
  }
  return result + compose(compose(square, increment), both)(x % 7);
}

export function fallbackFunction(use: boolean, x: i32): i32 {
  let chosen: ((x: i32) => i32) | null = null;
  if (use) {
    chosen = square;
  }
  const f: (x: i32) => i32 = chosen ?? ((y: i32): i32 => y * x);
  const g: ((x: i32) => i32) | null = chosen ?? null;
  if (g === null) {
    return f(7);
  }
  return f(7) + g(2);
}

// A captured variable is the variable itself: changes show on both sides.
export function sharedBothWays(start: i32): number {
  let value: i32 = start;
  const read: () => i32 = (): i32 => value;
  const bump: (by: i32) => void = (by: i32): void => {
    value += by;
  };
  const seen: i32[] = [];
  seen.push(read());
  value = value * 2;
  seen.push(read());
  bump(5);
  seen.push(value);
  value += read();
  seen.push(value);
  // The old value is read before the function that changes it runs.
  value += both(bump, 3);
  seen.push(value);
  return digits(seen);
}

function both(f: (x: i32) => void, x: i32): i32 {
  f(x);
  return x;
}

export function sharedStrings(rounds: i32): string {
  let text: string = "a";
  const add: (piece: string) => void = (piece: string): void => {
    text += piece;
  };
  const read: () => string = (): string => text;
  for (let i: i32 = 0; i < rounds; i++) {
    add(`${i}`);
    text += read();
    text = text.slice(0, 40);
  }
  text += suffix(add);
  return text;
}

function suffix(add: (piece: string) => void): string {
  add("<added>");
  return "<end>";
}

export function sharedParameter(n: i32, word: string): string {
  const change: () => void = (): void => {
    n += 1;
    word = word + "!";
  };
  change();
  change();
  return `${word}${n}`;
}

export function separateCounters(a: i32, b: i32): i32 {
  const first: () => i32 = counterFrom(a);
  const second: () => i32 = counterFrom(b);
  first();
  first();
  second();
  return first() * 1000 + second();
}

function counterFrom(start: i32): () => i32 {
  return (): i32 => {
    start++;
    return start;
  };
}

export function perIteration(length: i32): number {
  const readers: (() => i32)[] = [];
  for (let i: i32 = 0; i < length; i++) {
    readers.push((): i32 => i);
  }
  return digits(readers.map((read: () => i32): i32 => read()));
}

// The body changes the loop variable, so each round shares a cell with its
// closures, and the next round starts a new one.
export function perIterationChanged(length: i32): number {
  const readers: (() => i32)[] = [];
  for (let i: i32 = 0; i < length; i++) {
    readers.push((): i32 => i);
    if (i % 3 === 1) {
      i += 2;
      continue;
    }
    i += 0;
  }
  return digits(readers.map((read: () => i32): i32 => read()));
}

export function closureChangesCounter(length: i32): number {
  const readers: (() => i32)[] = [];
  for (let i: i32 = 0; i < length; i++) {
    const skip: () => void = (): void => {
      i++;
    };
    readers.push((): i32 => i);
    skip();
  }
  return digits(readers.map((read: () => i32): i32 => read()));
}

// The body and a condition each have their own `i`.
export function shadowedInLoop(length: i32): number {
  const readers: (() => i32)[] = [];
  for (let i: i32 = 0; keepGoing((): boolean => {
    i += 0;
    return i < length;
  }); i++) {
    let i: i32 = 90;
    i++;
    readers.push((): i32 => i);
  }
  return digits(readers.map((read: () => i32): i32 => read()));
}

function keepGoing(test: () => boolean): boolean {
  return test();
}

export function perItem(length: i32): number {
  const readers: (() => i32)[] = [];
  for (let item of range(length)) {
    readers.push((): i32 => item);
    item += 50;
  }
  for (const item of range(length)) {
    readers.push((): i32 => item);
  }
  return digits(readers.map((read: () => i32): i32 => read()));
}

export function capturedValues(n: i32): string {
  const name: string = `n${n}`;
  const list: i32[] = range(n);
  const holder: Counter = new Counter();
  const maybe: string | null = name;
  const describe: () => string = (): string => {
    const inner: () => string = (): string => `${name}/${list.length}/${holder.count}`;
    holder.count++;
    list.push(holder.count);
    return `${inner()} ${maybe ?? "none"} ${inner()}`;
  };
  const first: string = describe();
  return `${first} | ${describe()} | ${name} ${list.length}`;
}

class Counter {
  count: i32;
  step: () => void;

  constructor() {
    this.count = 0;
    this.step = (): void => {};
    this.step = (): void => {
      this.count += 1;
    };
  }

  incrementer(by: i32): () => i32 {
    return (): i32 => {
      this.count += by;
      return this.count;
    };
  }

  nested(): i32 {
    const run: () => i32 = (): i32 => {
      const again: () => i32 = (): i32 => this.count * 2;
      return again();
    };
    return run();
  }

  total(values: i32[]): i32 {
    values.forEach((value: i32): void => {
      this.count += value;
    });
    return values.map((value: i32): i32 => value + this.count).reduce(
      (sum: i32, value: i32): i32 => sum + value,
      this.count,
    );
  }

  self(): () => Counter {
    return (): Counter => this;
  }
}

export function thisInClosures(n: i32): i32 {
  const counter: Counter = new Counter();
  counter.step();
  counter.step();
  const add: () => i32 = counter.incrementer(n);
  add();
  add();
  const total: i32 = counter.total(range(n % 20));
  const same: Counter = counter.self()();
  if (same === counter) {
    return total * 1000 + counter.nested() + same.count;
  }
  return -1;
}

export function everyMethod(length: i32): string {
  const values: i32[] = range(length);
  const evens: i32[] = values.filter((v: i32): boolean => v % 2 === 0);
  const shifted: number[] = values.map((v: i32, i: number): number => v + i / 2);
  let visited: string = "";
  values.forEach((v: i32, i: i32): void => {
    visited += `${v}@${i};`;
  });
  const joined: string = values.reduce(
    (text: string, v: i32, i: number): string => `${text}${v}:${i},`,
    "",
  );
  const some: boolean = values.some((v: i32, i: i32): boolean => v + i > 6);
  const every: boolean = values.every((v: i32): boolean => v < 6);
  const found: i32 = values.findIndex((v: i32, i: i32): boolean => v * i > 8);
  const nested: i32[][] = values.map((v: i32): i32[] => range(v));
  const sizes: i32 = nested.reduce(
    (sum: i32, row: i32[]): i32 => sum + row.reduce((a: i32, b: i32): i32 => a + b, 0),
    0,
  );
  return `${evens.length} ${shifted.reduce((a: number, b: number): number => a + b, 0)} ${visited} ${joined} ${some} ${every} ${found} ${sizes}`;
}

function isEven(v: i32): boolean {
  return v % 2 === 0;
}

function add(total: i32, v: i32): i32 {
  return total + v;
}

// Callbacks given by name, from a variable, from a field and from a call.
export function namedCallbacks(length: i32): string {
  const values: i32[] = range(length);
  const holder: Handlers = { one: square, two: null, many: [] };
  let current: (x: i32) => i32 = increment;
  const test: (v: i32) => boolean = isEven;
  const a: i32[] = values.map(increment);
  const b: i32[] = values.map(current);
  const c: i32[] = values.map(holder.one);
  const d: i32[] = values.map(compose(square, increment));
  const e: i32[] = values.filter(isEven).filter(test);
  const f: i32 = values.reduce(add, 100);
  current = square;
  const g: i32[] = values.map(current);
  const h: boolean = values.some(test) && values.every(isEven);
  return `${digits(a)} ${digits(b)} ${digits(c)} ${digits(d)} ${digits(e)} ${f} ${digits(g)} ${h} ${values.findIndex(test)}`;
}

// A method keeps the function it was given even if the variable changes meanwhile.
export function callbackReplaced(length: i32): number {
  let f: (x: i32) => i32 = (x: i32): i32 => x + 1;
  const first: (x: i32) => i32 = (x: i32): i32 => {
    f = square;
    return x + 10;
  };
  f = first;
  const result: i32[] = range(length).map(f);
  result.push(f(7));
  return digits(result);
}

// Items added during a method are not visited.
export function growingArray(length: i32): number {
  const values: i32[] = range(length);
  const doubled: i32[] = values.map((v: i32): i32 => {
    values.push(v + 100);
    return v * 2;
  });
  values.forEach((v: i32): void => {
    if (v < 100) {
      values.push(v);
    }
  });
  const kept: i32[] = values.filter((v: i32): boolean => {
    if (values.length < 30) {
      values.push(1);
    }
    return v % 2 === 1;
  });
  return digits(doubled) + values.length * 1000 + kept.length;
}

// An array that gets shorter: the others end early, as in JavaScript.
export function shrinkingArray(length: i32): number {
  const values: i32[] = range(length);
  let seen: i32 = 0;
  values.forEach((v: i32): void => {
    seen = seen * 10 + v;
    if (values.length > 0) {
      values.pop();
    }
  });
  const others: i32[] = range(length);
  const kept: i32[] = others.filter((v: i32): boolean => {
    others.pop();
    return true;
  });
  return seen * 1000 + kept.length;
}

export function mapShrinks(length: i32): i32 {
  const values: i32[] = range(length);
  return values.map((v: i32): i32 => {
    values.pop(); // stop: map
    return v;
  }).length;
}

export function findShrinks(length: i32): i32 {
  const values: i32[] = range(length);
  return values.findIndex((v: i32): boolean => {
    values.pop();
    return false;
  });
}

export function indexInsideCallback(length: i32): i32 {
  const values: i32[] = range(length);
  return values.reduce((sum: i32, v: i32): i32 => {
    return sum + values[v + 1]; // stop: inside
  }, 0);
}

export function afterCallback(length: i32): i32 {
  const values: i32[] = range(length);
  const mapped: i32[] = values.map((v: i32): i32 => {
    return v;
  });
  return mapped[length]; // stop: after
}

export function storedClosureStops(divisor: i32): i32 {
  const remainder: (x: i32) => i32 = (x: i32): i32 => {
    return x % divisor; // stop: stored
  };
  return remainder(17);
}

// Recursion through function values.
class Walker {
  visit: (depth: i32) => string;

  constructor() {
    this.visit = (depth: i32): string => "";
  }
}

function makeWalker(): Walker {
  const walker: Walker = new Walker();
  walker.visit = (depth: i32): string => {
    if (depth === 0) {
      return "";
    }
    return walker.visit(depth - 1);
  };
  return walker;
}

export function recursionThroughField(depth: i32): string {
  return makeWalker().visit(depth);
}

function countDown(depth: i32): string {
  const step: (d: i32) => string = (d: i32): string => countDown(d);
  if (depth === 0) {
    return "done";
  }
  return step(depth - 1);
}

export function recursionThroughArrow(depth: i32): string {
  return countDown(depth);
}

interface Tree {
  children: Tree[];
  value: i32;
}

function build(depth: i32): Tree {
  const tree: Tree = { children: [], value: depth };
  if (depth > 0) {
    tree.children.push(build(depth - 1));
    tree.children.push(build(depth - 1));
  }
  return tree;
}

function sum(tree: Tree): i32 {
  return tree.children.reduce((total: i32, child: Tree): i32 => total + sum(child), tree.value);
}

export function recursionThroughMethod(depth: i32): i32 {
  return sum(build(depth));
}

function chain(depth: i32): i32 {
  const list: i32[] = [depth];
  return list.map((d: i32): i32 => {
    if (d === 0) {
      return 0;
    }
    return chain(d - 1);
  })[0];
}

export function deepRecursion(depth: i32): i32 {
  return chain(depth);
}

function apply(f: (f: i32) => i32, x: i32): i32 {
  return f(x);
}

function forever(x: i32): i32 {
  const words: string[] = ["x"];
  return apply(forever, x + words.length);
}

export function endlessThroughValue(x: i32): i32 {
  return forever(x);
}

export function longChain(length: i32): i32 {
  let f: () => i32 = (): i32 => 0;
  for (let i: i32 = 0; i < length; i++) {
    const previous: () => i32 = f;
    f = (): i32 => previous() + 1;
  }
  return f();
}

// Long chains that are built and freed without being called. Freeing them must
// not overflow the stack.
export function freedFunctionChain(length: i32): i32 {
  let f: () => i32 = (): i32 => 0;
  for (let i: i32 = 0; i < length; i++) {
    const previous: () => i32 = f;
    f = (): i32 => previous() + 1;
  }
  return length;
}

interface Link {
  next: (() => Link) | null;
  value: i32;
}

export function freedObjectChain(length: i32): i32 {
  let head: Link = { next: null, value: 0 };
  for (let i: i32 = 0; i < length; i++) {
    const previous: Link = head;
    head = { next: (): Link => previous, value: i };
  }
  const next: (() => Link) | null = head.next;
  if (next !== null) {
    return next().value;
  }
  return -1;
}
