// Interfaces, object literals and classes. Where nothing stops the program,
// results must equal plain JS. Lines marked `stop:` are where the run test
// expects a stop message to point.

export interface Point {
  x: number;
  y: number;
}

interface Named {
  readonly id: i32;
  name: string;
  active: boolean;
  tags: string[];
}

type Segment = { from: Point; to: Point };

// ----- Literals and fields -----

export function literals(n: number): string {
  const point: Point = { y: n, x: 1 };
  const named: Named = { id: 7, name: "a", active: true, tags: [] };
  const line: Segment = { from: point, to: { x: 2, y: 3 } };
  named.tags.push("t");
  return `${point.x} ${point.y} ${named.id} ${named.name} ${named.active} ${named.tags.length} ${line.from.y + line.to.y}`;
}

export function shorthand(x: number): number {
  const y: number = x * 2;
  const point: Point = { x, y };
  return point.x + point.y;
}

export function propertiesInOrder(): string {
  const log: string[] = [];
  const point: Point = { y: record(log, "y", 2), x: record(log, "x", 1) };
  return `${log[0]}${log[1]} ${point.x}${point.y}`;
}

function record(log: string[], text: string, value: number): number {
  log.push(text);
  return value;
}

// ----- Sharing -----

export function sharing(): string {
  const a: Point = { x: 1, y: 2 };
  const b: Point = a;
  b.x = 10;
  move(a);
  const points: Point[] = [a, b, { x: 0, y: 0 }];
  points[2] = points[0];
  points[2].y += 100;
  return `${a.x} ${a.y} ${points[1].x} ${points[1].y}`;
}

function move(point: Point): void {
  point.x += 5;
  point = { x: -1, y: -1 };
  point.y = 50;
}

export function identity(): string {
  const a: Point = { x: 1, y: 1 };
  const b: Point = a;
  const c: Point = { x: 1, y: 1 };
  const list: Point[] = [c, a];
  return `${a === b} ${a === c} ${a !== c} ${list[1] === a} ${!(list[0] === c)}`;
}

export function loopOverObjects(n: i32): number {
  const points: Point[] = [];
  for (let i: i32 = 0; i < n; i++) {
    points.push({ x: i, y: i * i });
  }
  for (const point of points) {
    point.x += point.y;
  }
  let total: number = 0;
  for (let i: i32 = 0; i < points.length; i++) {
    total += points[i].x;
  }
  return total;
}

// ----- Compound assignment -----

interface Totals {
  n: number;
  i: i32;
  s: string;
}

export function compoundFields(k: i32): string {
  const t: Totals = { n: 10, i: 10, s: "a" };
  t.n += k;
  t.n *= t.n;
  t.n /= k;
  t.n -= 1;
  t.n %= 7;
  t.n++;
  t.i += k * 2;
  t.i--;
  t.i %= k;
  t.s += k;
  t.s += "!" + t.s;
  return `${t.n} ${t.i} ${t.s}`;
}

export function zeroByZero(k: i32): number {
  const t: Totals = { n: 0, i: 0, s: "" };
  t.n /= k;
  return t.n * 2;
}

export function fieldOrder(): string {
  const log: i32[] = [];
  const items: Totals[] = [{ n: 1, i: 1, s: "x" }];
  // The object is chosen once, and the old value is read before `change` runs.
  items[choose(log)].i += change(items);
  items[choose(log)].n++;
  return `${items[0].i} ${items[0].n} ${log.length}`;
}

function choose(log: i32[]): i32 {
  log.push(0);
  return 0;
}

function change(items: Totals[]): i32 {
  items[0].i = 1000;
  return 5;
}

// ----- Classes -----

class Counter {
  private count: number = 0;
  readonly label: string;
  history: number[] = [];
  private step: number;

  constructor(label: string, step: number) {
    this.label = label;
    this.step = step;
  }

  increment(): void {
    this.count += this.step;
    this.history.push(this.count);
  }

  value(): number {
    return this.count;
  }

  describe(): string {
    return `${this.label}=${this.value()} after ${this.history.length}`;
  }

  sameAs(other: Counter): boolean {
    // A class may use the private fields of its other instances.
    return this.count === other.count && this !== other;
  }

  twice(): Counter {
    this.increment();
    this.increment();
    return this;
  }
}

export function counters(times: i32): string {
  const a: Counter = new Counter("a", 2);
  const b: Counter = new Counter("b", 3);
  for (let i: i32 = 0; i < times; i++) {
    a.increment();
  }
  b.twice().twice();
  return `${a.describe()}, ${b.describe()}, ${a.sameAs(b)}, ${a.sameAs(a)}, ${a.label}`;
}

class Order {
  log: string = "";
  first: string = this_is_first();
  second: number;
  third: number;

  constructor(start: number) {
    const doubled: number = start * 2;
    this.second = doubled;
    this.second += 1;
    for (let i: i32 = 0; i < 3; i++) {
      this.second++;
    }
    this.third = this.second * 10;
    // Every field has a value now, so `this` may be used.
    this.note("made");
    this.third += this.second;
    remember(this);
  }

  note(text: string): void {
    this.log += text;
  }
}

function this_is_first(): string {
  return "first";
}

function remember(order: Order): void {
  order.note(" and kept");
}

export function construction(start: number): string {
  const order: Order = new Order(start);
  return `${order.first} ${order.second} ${order.third} ${order.log}`;
}

class Empty {}

class Defaults {
  total: i32 = 5;
}

export function constructedAndDropped(): string {
  const log: Totals = { n: 0, i: 0, s: "" };
  new Announcer(log);
  new Announcer(log);
  return log.s;
}

class Announcer {
  constructor(log: Totals) {
    log.s += "hi;";
  }
}

export function noConstructor(): i32 {
  const a: Empty = new Empty();
  const b: Empty = new Empty();
  const d: Defaults = new Defaults();
  if (a === b) {
    return -1;
  }
  return d.total;
}

class Account {
  readonly owner: string;
  balance: i32 = 0;

  constructor(owner: string) {
    this.owner = owner;
    if (owner.length === 0) {
      this.owner = "nobody";
    }
  }

  deposit(amount: i32): Account {
    this.balance += amount;
    return this;
  }

  withdraw(amount: i32): i32 {
    this.balance -= fee(amount);
    return this.balance;
  }
}

function fee(amount: i32): i32 {
  return amount + 1;
}

export function accounts(name: string, amount: i32): string {
  const account: Account = new Account(name).deposit(amount).deposit(amount);
  const left: i32 = account.withdraw(1);
  return `${account.owner}:${left}:${new Account("x").balance}`;
}

class Vector {
  constructor() {}

  length(x: number, y: number): number {
    return x * x + y * y;
  }

  // Method names that Rust or the runtime also use.
  new(): number {
    return 1;
  }
  clone(): number {
    return 2;
  }
  get(): number {
    return 3;
  }
  set(value: number): number {
    return value;
  }
  match(type: number): number {
    return type;
  }
  self(): Vector {
    return this;
  }
  into(value: i32): i32 {
    return value + 1;
  }
  try_into(value: i32): i32 {
    return value + 2;
  }
}

interface Odd {
  type: number;
  self: number;
  clone: number;
  get: number;
  match: string;
  Some: boolean;
}

export function oddNames(): string {
  const v: Vector = new Vector();
  const w: Vector = v.self();
  const odd: Odd = { type: 1, self: 2, clone: 3, get: 4, match: "m", Some: true };
  odd.type += odd.self;
  odd.clone++;
  return `${w.into(1)}${w.try_into(1)}${w.new()}${w.clone()}${w.get()}${w.set(4)}${w.match(5)}${v === w} ${v.length(1, 2)} ${odd.type}${odd.self}${odd.clone}${odd.get}${odd.match}${odd.Some}`;
}

// ----- Types that refer to each other -----

class Tree {
  value: i32;
  children: Tree[] = [];

  constructor(value: i32) {
    this.value = value;
  }

  add(child: Tree): Tree {
    this.children.push(child);
    return this;
  }

  sum(): i32 {
    let total: i32 = this.value;
    for (const child of this.children) {
      total += child.sum();
    }
    return total;
  }
}

export function tree(depth: i32): i32 {
  return grow(depth).sum();
}

function grow(depth: i32): Tree {
  const node: Tree = new Tree(depth);
  if (depth > 0) {
    node.add(grow(depth - 1)).add(grow(depth - 1));
  }
  return node;
}

export function cycle(): i32 {
  // The two nodes keep each other alive, so this memory is never freed.
  const a: Tree = new Tree(1);
  const b: Tree = new Tree(2);
  a.add(b);
  b.add(a);
  return a.children[0].children[0].value + b.children[0].value;
}

// ----- Must stop with an error -----

class Stack {
  private items: i32[] = [];

  push(item: i32): void {
    this.items.push(item);
  }

  pop(): i32 {
    return this.items.pop(); // stop: method
  }
}

export function popStack(extra: i32): i32 {
  const stack: Stack = new Stack();
  stack.push(1);
  let last: i32 = 0;
  for (let i: i32 = 0; i <= extra; i++) {
    last = stack.pop();
  }
  return last;
}

class Checked {
  value: i32;

  constructor(value: i32, limits: i32[]) {
    this.value = limits[value]; // stop: constructor
  }
}

export function construct(index: i32): i32 {
  return new Checked(index, [10, 20]).value;
}

export function addToField(amount: i32): i32 {
  const t: Totals = { n: 0, i: 2147483000, s: "" };
  t.i += amount; // stop: field
  return t.i;
}
