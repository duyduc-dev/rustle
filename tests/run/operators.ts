// Bitwise operators, `do ... while`, and assignments such as `??=`.

export function whole(a: i32, b: i32): string {
  return `${a & b} ${a | b} ${a ^ b} ${~a} ${a << b} ${a >> b} ${a >>> b}`;
}

export function fractions(a: number, b: number): string {
  return `${a & b} ${a | b} ${a ^ b} ${~a} ${a << b} ${a >> b} ${a >>> b}`;
}

export function mixed(a: number, b: i32): string {
  return `${a & b} ${b | a} ${a << b} ${b >>> a} ${~(a + b)} ${a | 0}`;
}

// The order in which Rust and JavaScript group operators differs.
export function grouped(a: i32, b: i32, c: i32): string {
  const first: boolean = (a & b) === c;
  return `${a | b & c} ${(a | b) & c} ${a ^ b | c} ${a & b ^ c} ${a + b << c} ${a + (b << c)} ${a << b << c} ${a << (b << c)} ${a - (b | c)} ${-(a & b)} ${~(a | b)} ${(a >> b) * 2} ${first} ${(a | b) > c && (a & c) !== 0} ${~a & ~b} ${a & (b & c)} ${-1 << c}`;
}

export function compounds(a: i32, n: number): string {
  let x: i32 = a;
  x &= 0xff;
  x |= 0x100;
  x ^= a;
  x <<= 3;
  x >>= 1;
  let y: number = n;
  y >>>= 2;
  y |= a;
  y <<= 1;
  return `${x} ${y}`;
}

class Box1 {
  bits: i32 = 0;
  name: string | null = null;
  ready: boolean = false;
  mark(flag: i32): i32 {
    this.bits |= 1 << flag;
    this.name ??= `first ${flag}`;
    this.ready ||= flag > 2;
    return this.bits;
  }
}

function logged(log: string[], value: boolean): boolean {
  log.push(`asked ${value}`);
  return value;
}

let seen: i32 = 0;
let label: string | null = null;

export function assigning(n: i32): string {
  const box: Box1 = new Box1();
  box.mark(n);
  box.mark(n + 1);
  const log: string[] = [];
  let some: boolean = n > 0;
  some ||= logged(log, true);
  some &&= logged(log, n > 1);
  some &&= logged(log, false);
  let text: string | null = n > 2 ? "given" : null;
  text ??= log.join(";");
  seen |= n;
  label ??= `set by ${n}`;
  return `${box.bits} ${box.name ?? "-"} ${box.ready} ${some} ${text ?? "-"} ${log.length} ${seen} ${label ?? "-"}`;
}

export function digits(n: i32): string {
  let left: i32 = n;
  let out: string = "";
  do {
    out = `${left % 10}${out}`;
    left = (left - left % 10) / 10 | 0;
  } while (left > 0);
  return out;
}

export function skipping(n: i32): i32 {
  let i: i32 = 0;
  let sum: i32 = 0;
  do {
    i++;
    if (i % 3 === 0) {
      continue;
    }
    if (i > 20) {
      break;
    }
    sum += i;
  } while (i < n);
  return sum * 1000 + i;
}

// The condition sees the variables around the loop, not those inside it.
export function shadowed(n: i32): i32 {
  const step: i32 = n;
  let i: i32 = 0;
  do {
    const step: i32 = 1;
    i += step;
  } while (i < step);
  return i;
}

export function nested(n: i32): i32 {
  let total: i32 = 0;
  let i: i32 = 0;
  do {
    let j: i32 = 0;
    do {
      j++;
      if (j === 2) {
        continue;
      }
      total += j;
    } while (j < i);
    i++;
  } while (i < n);
  return total;
}

class Link {
  next: Link | null = null;
  value: i32;
  constructor(value: i32) {
    this.value = value;
  }
}

export function walk(n: i32): i32 {
  let head: Link = new Link(0);
  for (let i: i32 = 1; i < n; i++) {
    const link: Link = new Link(i);
    link.next = head;
    head = link;
  }
  let current: Link | null = head;
  let total: i32 = 0;
  do {
    const here: Link | null = current;
    if (here === null) {
      break;
    }
    total += here.value;
    current = here.next;
  } while (current !== null);
  return total;
}

export function hash(text: string): number {
  let value: i32 = 0x811c9dc5 | 0;
  for (let i: i32 = 0; i < text.length; i++) {
    value ^= text.charCodeAt(i);
    value = (value << 5) - 0 | value >>> 27;
  }
  return value >>> 0;
}
