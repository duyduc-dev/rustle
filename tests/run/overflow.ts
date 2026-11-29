// Endless recursion of every kind. None may leave the module unusable.

export function plain(n: i32): i32 {
  if (n === -1) {
    return 0;
  }
  return plain(n + 1) + 1;
}

export function remainder(n: number): number {
  if (n < 0) {
    return 0;
  }
  return remainder((n + 1) % 1000) + remainder(n + 2);
}

export function divides(n: number): number {
  if (n < 0) {
    return 0;
  }
  return divides(n / 2 + 1) + n / 3;
}

export function dividesInPlace(n: number): number {
  let m: number = n;
  m /= 2;
  if (m < 0) {
    return 0;
  }
  return dividesInPlace(m + 4) + m;
}

export function converts(n: number): i32 {
  if (n < 0) {
    return 0;
  }
  return converts(n + 0.5) + toI32(n % 100);
}

export function callsStringHelper(n: i32): i32 {
  if (n === -1) {
    return 0;
  }
  return callsStringHelper(n + 1) + width(n);
}

function width(n: i32): i32 {
  const text: string = `${n}-${n}`;
  return text.length;
}

export function mutualOne(n: i32): i32 {
  if (n === -1) {
    return 0;
  }
  return mutualTwo(n + 1) + 1;
}

function mutualTwo(n: i32): i32 {
  const items: i32[] = [n, n + 1];
  return mutualOne(items[1]) + items[0];
}

class Walker {
  seen: i32 = 0;

  walk(n: i32): i32 {
    this.seen++;
    if (n === -1) {
      return 0;
    }
    return this.walk(n + 1) + 1;
  }
}

export function method(n: i32): i32 {
  return new Walker().walk(n);
}

// Holds a lot of memory while a recursion runs out of stack. The JS engine ends
// the call, and that memory must not stay lost: there would soon be none left.
export function holding(items: i32, n: i32): i32 {
  const held: i32[] = [];
  for (let i: i32 = 0; i < items; i++) {
    held.push(i);
  }
  return plain(n) + held.length;
}

// Ordinary work that must still be right afterwards.
export function fine(n: i32): string {
  const items: string[] = [`${n}`, "x"];
  items.push(items[0] + items[1]);
  return `${items[2]} ${n / 4} ${toI32(n + 0.5)} ${plain(-1)}`;
}
