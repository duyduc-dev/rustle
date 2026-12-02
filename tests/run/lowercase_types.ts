// A type name that starts with a lowercase letter.

interface point {
  x: i32;
  y: i32;
}

class counter {
  total: i32 = 0;
  add(by: i32): i32 {
    this.total += by;
    return this.total;
  }
}

export function sum(x: i32, y: i32): i32 {
  const p: point = { x, y };
  const c = new counter();
  c.add(p.x);
  return c.add(p.y);
}
