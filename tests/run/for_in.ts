// `for (const key in record)`: the keys of a `Record`, in the order of `Object.keys`.

export function keysInOrder(): string {
  const r: Record<string, i32> = { b: 1, "2": 2, a: 3 };
  r["1"] = 4;
  let out = "";
  for (const key in r) {
    out += key + "=" + (r[key] ?? 0) + ";";
  }
  return out;
}

export function sumValues(a: i32, b: i32): number {
  const r: Record<string, number> = { first: a, second: b };
  let total = 0;
  for (const key in r) {
    total += r[key] ?? 0;
  }
  return total;
}

export function emptyRecord(): number {
  const r: Record<string, i32> = {};
  let count = 0;
  for (const key in r) {
    count += key.length + 1;
  }
  return count;
}

// `let`, `break` and `continue` work as in a `for ... of`.
export function firstLong(words: string): string {
  const r: Record<string, i32> = {};
  for (const word of words.split(" ")) {
    r[word] = word.length;
  }
  let found = "none";
  for (let key in r) {
    if (key.length < 3) {
      continue;
    }
    found = key;
    break;
  }
  return found;
}

// A new entry made inside the loop is not visited (the keys are taken first); the
// same in JS, where an entry added during `for ... in` may or may not be.
export function nested(): string {
  const outer: Record<string, i32> = { x: 1, y: 2 };
  let out = "";
  for (const a in outer) {
    const inner: Record<string, i32> = { p: 1, q: 2 };
    for (const b in inner) {
      out += a + b + ",";
    }
  }
  return out;
}
