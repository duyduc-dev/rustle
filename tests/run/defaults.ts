// Default values of parameters.

type Mode = "loud" | "quiet";

interface Point {
  x: i32;
  y: i32;
}

const STEP: i32 = 3;
let calls: i32 = 0;
let log: string = "";

function note(text: string): i32 {
  log += text;
  calls++;
  return calls;
}

export function greet(name: string = "world", mark: string = "!", times: i32 = 1): string {
  return `hello ${name}${mark}`.repeat(times);
}

export function mixed(a: i32, b: number = 2.5, c: boolean = false, mode: Mode = "quiet", d: i32 = STEP * -2): string {
  return `${a} ${b} ${c} ${mode} ${d}`;
}

function collect(item: i32, into: i32[] = []): string {
  into.push(item);
  return into.join();
}

function numbered(id: i32 = note("d"), tag: string = `#${note("t")}`): string {
  return `${id}${tag}`;
}

function origin(at: Point = { x: 0, y: STEP }, extra: Point | null = null): string {
  at.x++;
  return `${at.x},${at.y},${extra === null}`;
}

function apply(value: i32, with_: (v: i32) => i32 = (v: i32): i32 => v + STEP): i32 {
  return with_(value);
}

function depth(n: i32, so: string = "."): string {
  return n === 0 ? so : depth(n - 1, so + ".") + depth(0);
}

class Counter {
  total: i32;
  step: i32;

  constructor(total: i32 = 0, step: i32 = STEP) {
    this.total = total;
    this.step = step;
  }

  add(times: i32 = 1, extra: i32 = note("e")): i32 {
    this.total += times * this.step + extra;
    return this.total;
  }
}

const first: string = greet();

export function calls_(item: i32): string {
  calls = 0;
  log = "";
  const own: i32[] = [9];
  const lists: string = `${collect(item)} ${collect(item)} ${collect(item, own)} ${own.length}`;
  // The arguments given come first, then the values for those left out.
  const ids: string = `${numbered()} ${numbered(note("a"))} ${numbered(7, "z")}`;
  const shared: Point = { x: 5, y: 5 };
  const points: string = `${origin()} ${origin()} ${origin(shared)} ${origin(shared, shared)}`;
  const applied: string = `${apply(item)} ${apply(item, (v: i32): i32 => -v)}`;
  const a: Counter = new Counter();
  const b: Counter = new Counter(10);
  const c: Counter = new Counter(item, 1);
  const sums: string = `${a.add()} ${b.add(2)} ${c.add(3, 4)} ${a.add(note("g"))}`;
  return `${lists} | ${ids} | ${points} | ${applied} | ${sums} | ${depth(3)} | ${log} ${calls} | ${first} ${greet("you", "?", 2)}`;
}
