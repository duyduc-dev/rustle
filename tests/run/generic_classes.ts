// Generic classes and interfaces: one copy of the declaration for each set of types.

class Box<T> {
  value: T;
  constructor(value: T) {
    this.value = value;
  }
  get(): T {
    return this.value;
  }
  set(value: T): void {
    this.value = value;
  }
}

interface Pair<A, B> {
  first: A;
  second: B;
}

class Stack<T> {
  private items: T[] = [];
  push(item: T): void {
    this.items.push(item);
  }
  size(): number {
    return this.items.length;
  }
  peek(): T | null {
    if (this.items.length === 0) {
      return null;
    }
    return this.items[this.items.length - 1];
  }
}

// A class that refers to itself.
class Node<T> {
  value: T;
  next: Node<T> | null = null;
  constructor(value: T) {
    this.value = value;
  }
}

class Chain<T> {
  head: Node<T> | null = null;
  length: number = 0;
  add(value: T): void {
    const node = new Node<T>(value);
    node.next = this.head;
    this.head = node;
    this.length += 1;
  }
}

class Point {
  x: number;
  constructor(x: number) {
    this.x = x;
  }
}

function makeBox<T>(value: T): Box<T> {
  return new Box<T>(value);
}

function swap<A, B>(pair: Pair<A, B>): Pair<B, A> {
  return { first: pair.second, second: pair.first };
}

export function numbers(): number {
  const a = new Box<number>(4);
  a.set(a.get() + 1);
  return a.get();
}

export function strings(): string {
  const a = new Box<string>("a");
  const b = new Box<string>("b");
  a.set(a.get() + b.get());
  return a.get();
}

export function stacks(): string {
  const s = new Stack<string>();
  const empty = s.peek();
  s.push("x");
  s.push("y");
  const top = s.peek();
  const n = new Stack<number>();
  n.push(3);
  return `${empty ?? "none"} ${top ?? "none"} ${s.size()} ${n.size()} ${n.peek() ?? -1}`;
}

export function pairs(): string {
  const p: Pair<number, string> = { first: 1, second: "x" };
  const q = swap(p);
  return `${p.first}${p.second} ${q.first}${q.second}`;
}

export function chains(): number {
  const c = new Chain<number>();
  c.add(1);
  c.add(2);
  c.add(3);
  let total = 0;
  let at = c.head;
  while (at !== null) {
    total = total * 10 + at.value;
    at = at.next;
  }
  return total + c.length * 1000;
}

export function objects(): number {
  const b = new Box<Point>(new Point(6));
  b.get().x += 1;
  return b.get().x;
}

export function boxesOfBoxes(): number {
  const inner = new Box<number>(5);
  const outer = new Box<Box<number>>(inner);
  outer.get().set(9);
  return inner.get();
}

export function throughFunction(): string {
  const a = makeBox(7);
  const b = makeBox("seven");
  return `${a.get() + 1} ${b.get()}`;
}

export function arrays(): number {
  const boxes: Box<number>[] = [new Box<number>(1), new Box<number>(2)];
  let sum = 0;
  for (const b of boxes) {
    sum += b.get();
  }
  return sum;
}
