// A check narrows a top-level `let` until something could change it.

interface Item {
  id: i32;
}

let current: Item | null = null;
let total: i32 | null = null;
let label: string | null = null;

function reset(): void {
  current = null;
  total = null;
}

export function pick(n: i32): i32 {
  if (n > 0) {
    current = { id: n };
  }
  if (current !== null) {
    return current.id;
  }
  return -1;
}

export function early(n: i32): i32 {
  if (current === null) {
    return 0;
  }
  const seen: i32 = current.id;
  reset();
  return seen + n;
}

export function assigned(n: i32): i32 {
  total = n;
  const a: i32 = total + 1;
  label = "x";
  return a + label.length;
}

export function guarded(n: i32): i32 {
  if (current !== null && current.id > n) {
    return current.id - n;
  }
  return 0;
}

export function untilCall(n: i32): i32 {
  current = { id: n };
  if (current !== null) {
    const before: i32 = current.id;
    reset();
    return before + (current === null ? 100 : 0);
  }
  return -1;
}

export function looped(n: i32): i32 {
  current = { id: 1 };
  let sum: i32 = 0;
  let i: i32 = 0;
  while (current !== null && i < n) {
    sum += current.id;
    i++;
    if (i === 2) {
      reset();
    }
  }
  return sum;
}

export function state(): i32 {
  return current === null ? 0 : current.id;
}
