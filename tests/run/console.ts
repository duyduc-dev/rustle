// `console.log`: the output must be the same as in JS, character for character.

interface Point {
  x: number;
  y: number;
}

interface Circle {
  kind: "circle";
  center: Point;
  radius: number;
}

interface Square {
  kind: "square";
  side: i32;
}

type Shape = Circle | Square;

class Node {
  value: i32;
  next: Node | null = null;
  tags: string[] = [];

  constructor(value: i32) {
    this.value = value;
  }
}

class Button {
  label: string = "go";
  pressed: boolean = false;
  // Functions have no names here: JS would show the name a function got from
  // the variable or property it was first stored in, which tsrs does not keep.
  actions: ((times: i32) => i32)[] = [(times: i32): i32 => times + 1];
}

class Empty {}

export function simple(a: number, i: i32, b: boolean, s: string): void {
  console.log(a, i, b, s);
  console.log(s);
  console.log();
  console.log("sum", a + i, `${s}!`, null);
}

export function special(): void {
  console.log(0, -0, 1 / 0, -1 / 0, 0 / 0, 1e21, 1e-7, 0.1 + 0.2);
  console.log("%d items at %s", 3, "home");
  console.log("%o", "text");
  console.log("\ud800 😀 \n end", "");
}

export function nullable(n: i32): void {
  const maybe: string | null = n > 0 ? "yes" : null;
  const mixed: number | string | boolean = n > 1 ? n : n > 0 ? "one" : false;
  console.log(maybe, mixed);
}

export function arrays(n: i32): void {
  const numbers: i32[] = [];
  for (let i: i32 = 0; i < n; i++) {
    numbers.push(i);
  }
  const nested: number[][] = [[1.5, 2], [], [-0]];
  const words: (string | null)[] = ["a", null, "b c"];
  console.log(numbers);
  console.log(nested, words, [true, false]);
  console.log("same", numbers, numbers);
}

export function objects(): void {
  const origin: Point = { x: 0, y: -1.5 };
  const circle: Circle = { kind: "circle", center: origin, radius: 2 };
  const square: Square = { kind: "square", side: 3 };
  const shapes: Shape[] = [circle, square];
  const one: Shape = square;
  console.log(origin);
  console.log(circle, one);
  console.log(shapes);
  console.log([origin, origin], new Empty());
}

export function classes(length: i32): void {
  let head: Node | null = null;
  for (let i: i32 = 0; i < length; i++) {
    const node: Node = new Node(i);
    node.next = head;
    node.tags.push(`n${i}`);
    head = node;
  }
  console.log(head);
  console.log(new Button());
}

export function cycles(): void {
  const first: Node = new Node(1);
  const second: Node = new Node(2);
  first.next = second;
  second.next = first;
  console.log(first);
  const self: Node = new Node(3);
  self.next = self;
  console.log([self, first]);
}

function twice(x: i32): i32 {
  return x * 2;
}

// Functions written where they are printed, in lists and by name.
export function functions(first: boolean): void {
  console.log([(x: i32): i32 => x + 1]);
  // JS would show this one's name, so it is compiled but never printed.
  if (first && !first) {
    console.log(twice, [twice]);
  }
  const chosen: (x: i32) => i32 = first ? twice : (x: i32): i32 => x;
  console.log(chosen(4), [chosen(5)]);
}

class Counter {
  count: i32 = 0;
  show(): void {
    this.count++;
    console.log(this, [this]);
  }
  later(): () => void {
    return (): void => console.log("later", this.count);
  }
}

export function methods(n: i32): void {
  const counter: Counter = new Counter();
  const print: () => void = counter.later();
  for (let i: i32 = 0; i < n; i++) {
    counter.show();
  }
  [1, 2].forEach((x: number): void => console.log(x));
  print();
  return console.log("end");
}

// Printing in a function that calls itself, so deeply that the stack runs out.
// Printing many values takes a lot of memory in every call.
export function down(n: i32): void {
  if (n > 0) {
    down(n - 1);
    console.log(n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n, n);
  }
}

export function levels(n: i32): void {
  const items: number[] = [n, 2];
  console.error("error", n, items);
  console.warn("warn", null);
  console.info("info %s", "here");
  console.debug("debug", items.length > 1);
  console.error();
}

export function showing(n: i32): void {
  const rows: Point[] = [{ x: 1, y: 2 }, { x: n, y: -0 }];
  const none: Point[] = [];
  console.table(rows);
  console.table(rows, ["y"]);
  console.table(rows, ["y", "x", "missing"]);
  console.table(none, []);
  console.table(n);
  console.table([new Node(n)]);
  console.dir(rows[0]);
  console.dirxml(rows, n);
  console.trace();
  console.trace("at", rows[1]);
}

export function grouping(n: i32): void {
  console.group("rows %d", n);
  for (let i: i32 = 0; i < n; i++) {
    console.group();
    console.count("row");
    console.log(i);
  }
  for (let i: i32 = 0; i < n; i++) {
    console.groupEnd();
  }
  console.groupCollapsed("closed", [n]);
  console.count();
  console.countReset();
  console.countReset("row");
  console.groupEnd();
  console.groupEnd();
  console.clear();
}

export function timing(label: string, n: i32): void {
  console.time();
  console.time(label);
  console.timeLog();
  console.timeLog(label, n, [n]);
  console.timeEnd(label);
  console.timeEnd();
}

// Only a false condition prints, but every argument is worked out first.
export function asserting(n: i32): i32 {
  const seen: i32[] = [];
  console.assert(n > 0);
  console.assert(n > 1, "n is", n, seen.push(1));
  console.assert(n < 0, seen);
  console.assert(false, "%s", "always", null);
  return seen.length;
}

// Printing must not change anything, or run out of stack.
export function long(length: i32): i32 {
  let head: Node = new Node(0);
  for (let i: i32 = 1; i < length; i++) {
    const node: Node = new Node(i);
    node.next = head;
    head = node;
  }
  console.log("a long list", head);
  return head.value;
}
