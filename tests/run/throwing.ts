// `throw new Error(...)`.

interface Item {
  name: string;
  count: i32;
}

class Account {
  balance: i32;

  constructor(start: i32) {
    if (start < 0) {
      throw new RangeError(`cannot start with ${start}`); // stop: start
    }
    this.balance = start;
  }

  take(amount: i32): void {
    if (amount > this.balance) {
      throw new Error("not enough money"); // stop: money
    }
    this.balance -= amount;
  }
}

function positive(n: i32): i32 {
  if (n > 0) {
    return n;
  }
  throw new Error("not positive: " + n); // stop: positive
}

function find(items: Item[], name: string): Item {
  const found: Item | null = items.find((item: Item): boolean => item.name === name) ?? null;
  if (found === null) {
    throw new Error(`no item called "${name}"`); // stop: item
  }
  // The check above leaves only an `Item`.
  return found;
}

type Mode = "add" | "double";

function apply(mode: Mode, n: i32): i32 {
  switch (mode) {
    case "add":
      return n + 1;
    case "double":
      return n * 2;
    default:
      throw new Error("no such mode");
  }
}

function never(): i32 {
  throw new TypeError(); // stop: empty
}

export function totals(n: i32): string {
  const account: Account = new Account(100);
  account.take(n);
  const items: Item[] = [{ name: "a", count: 1 }, { name: "b", count: positive(n) }];
  const small: i32[] = [1, 2, 3];
  const checked: i32[] = small.map((v: i32): i32 => {
    if (v > n) {
      throw new Error(`${v} is over ${n} 😀`); // stop: over
    }
    return v;
  });
  return `${account.balance} ${find(items, "b").count} ${apply("add", n)} ${apply("double", n)} ${checked.join()}`;
}

export function opening(start: i32): i32 {
  return new Account(start).balance;
}

export function looking(name: string): i32 {
  return find([{ name: "only", count: 7 }], name).count;
}

export function empty(really: boolean): i32 {
  if (really) {
    return never();
  }
  return 0;
}

// A stop inside deep recursion is reported like any other.
function descend(n: i32, text: string): string {
  if (n === 0) {
    throw new Error(text); // stop: bottom
  }
  return descend(n - 1, text);
}

export function deep(n: i32): string {
  return descend(n, "bottom");
}
