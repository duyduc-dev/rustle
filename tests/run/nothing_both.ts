// `T | null | undefined`: three states, told apart as in JavaScript.

function make(which: i32): i32 | null | undefined {
  if (which === 0) return null;
  if (which === 1) return undefined;
  return which * 10;
}

function kind(v: i32 | null | undefined): string {
  if (v === null) return "null";
  if (v === undefined) return "undefined";
  return `value ${v}`;
}

export function states(which: i32): string {
  return kind(make(which));
}

export function either(which: i32): i32 {
  const v: i32 | null | undefined = make(which);
  return v ?? -1;
}

export function chained(which: i32): string {
  const v: i32 | null | undefined = make(which);
  if (v !== null && v !== undefined) return `has ${v + 1}`;
  if (v === null) return "was null";
  return "was undefined";
}

export function reversed(which: i32): string {
  const v: i32 | null | undefined = make(which);
  if (v !== undefined) {
    const w: i32 | null = v;
    return w === null ? "null" : `value ${w}`;
  }
  const x: i32 | undefined = v;
  return x === undefined ? "undefined" : "?";
}

export function narrowedNull(which: i32): string {
  const v: i32 | null | undefined = make(which);
  if (v === null) {
    const n: i32 | null = v;
    return n === null ? "null" : "?";
  }
  return "other";
}

export function assign(which: i32): string {
  let v: i32 | null | undefined = 5;
  const first = kind(v);
  if (which === 0) v = null;
  if (which === 1) v = undefined;
  if (which === 2) {
    const n: i32 | null = null;
    v = n;
  }
  if (which === 3) {
    const u: i32 | undefined = undefined;
    v = u;
  }
  if (which === 4) {
    const n: i32 | null = 7;
    v = n;
  }
  if (which === 5) {
    const u: i32 | undefined = 8;
    v = u;
  }
  return `${first} ${kind(v)}`;
}

export function bang(which: i32): i32 {
  const v: i32 | null | undefined = make(which);
  return v! + 1;
}

export function orValue(which: i32): i32 {
  const v: i32 | null | undefined = make(which);
  return v || 99;
}

export function print(which: i32): void {
  const v: i32 | null | undefined = make(which);
  console.log(v);
}

class Slot {
  item: i32 | null | undefined = undefined;
  label(): string {
    return kind(this.item);
  }
}

export function inField(which: i32): string {
  const b = new Slot();
  const before = b.label();
  b.item = make(which);
  return `${before} ${b.label()}`;
}

export function option(which: i32): string {
  const v: i32 | null | undefined = make(which);
  const text: string | undefined = v?.toString();
  return text === undefined ? "none" : text;
}

class Link {
  next: Link | null | undefined = undefined;
  value: i32;
  constructor(value: i32) {
    this.value = value;
  }
}

export function chain(length: i32, end: i32): i32 {
  let head: Link | null | undefined = undefined;
  for (let i: i32 = 0; i < length; i++) {
    const link = new Link(i + 1);
    link.next = head;
    head = link;
  }
  if (end === 1) {
    const last = new Link(100);
    last.next = null;
    const start: Link | null | undefined = last;
    return start ? start.value : -1;
  }
  let sum: i32 = 0;
  let at: Link | null | undefined = head;
  while (at) {
    sum += at.value;
    at = at.next;
  }
  return sum;
}

export function longChain(length: i32): i32 {
  let head: Link | null | undefined = undefined;
  for (let i: i32 = 0; i < length; i++) {
    const link = new Link(1);
    link.next = head;
    head = link;
  }
  return head ? head.value : 0;
}

export function falsy(text: string | null | undefined): string {
  if (!text) {
    return "falsy";
  }
  return text;
}

export function texts(a: string | null | undefined, which: i32): string {
  return `${a ?? "none"}${which}`;
}

export function arrow(which: i32): i32 {
  const read = (x: i32 | null | undefined): i32 => x ?? 3;
  return read(which === 0 ? null : which === 1 ? undefined : which);
}
