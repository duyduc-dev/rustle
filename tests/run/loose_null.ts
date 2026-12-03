// `x == null` and `x != null` ask about both `null` and `undefined`, as in JS.

interface Node {
  value: i32;
  next: Node | null;
}

function text(k: i32): string | null {
  return k === 0 ? null : "x" + k;
}

function number(k: i32): number | undefined {
  return k === 0 ? undefined : k;
}

function three(k: i32): string | null | undefined {
  if (k === 0) {
    return null;
  }
  if (k === 1) {
    return undefined;
  }
  return "yy";
}

export function either(i: i32): string {
  const a = text(i % 2);
  const b = number(i % 3);
  const c = three(i % 3);
  let out = "";
  if (a == null) {
    out += "a";
  }
  if (b != null) {
    out += "b" + b;
  }
  if (c == undefined) {
    out += "c";
  }
  if (c != null) {
    out += "C" + c.length;
  }
  if (null == a) {
    out += "!";
  }
  return out;
}

export function narrowed(i: i32): number {
  const a = three(i);
  if (a == null) {
    return -1;
  }
  return a.length;
}

export function narrowedElse(i: i32): number {
  const a = text(i);
  if (a != null) {
    return a.length;
  } else {
    return 0;
  }
}

export function chain(depth: i32): i32 {
  let head: Node | null = null;
  for (let i: i32 = 0; i < depth; i++) {
    head = { value: i, next: head };
  }
  let total: i32 = 0;
  let node: Node | null = head;
  while (node != null) {
    total += node.value;
    node = node.next;
  }
  return total;
}

export function asValue(i: i32): boolean {
  const a = three(i) === "yy" ? 0 : number(i);
  const missing = a == null;
  return missing || a === 0;
}
