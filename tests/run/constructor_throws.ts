// An error thrown in a constructor reaches the `try` around `new`, as in JS.

class Range {
  constructor(
    public low: number,
    public high: number,
  ) {
    if (low > high) {
      throw new Error(`bad range ${low}..${high}`);
    }
  }

  size(): number {
    return this.high - this.low;
  }
}

// Makes a `Range`, so it passes the error on too.
class Pair {
  first: Range;
  second: Range;

  constructor(a: number, b: number, c: number) {
    this.first = new Range(a, b);
    this.second = new Range(b, c);
  }

  total(): number {
    return this.first.size() + this.second.size();
  }
}

class Account {
  balance = 0;
  log = "";

  constructor(initial: number) {
    this.balance = initial;
    this.log = "opened";
    if (initial < 0) {
      throw new Error("negative");
    }
    this.log += " ok";
  }
}

export function sized(low: number, high: number): string {
  try {
    const range = new Range(low, high);
    return `size ${range.size()}`;
  } catch (e) {
    return e instanceof Error ? e.message : "?";
  }
}

export function paired(a: number, b: number, c: number): string {
  try {
    return `total ${new Pair(a, b, c).total()}`;
  } catch (e) {
    return e instanceof Error ? `pair: ${e.message}` : "?";
  }
}

export function opened(initial: number): string {
  try {
    const account = new Account(initial);
    return `${account.balance} ${account.log}`;
  } catch (e) {
    return e instanceof Error ? e.message : "?";
  }
}

export function inFinally(low: number, high: number): string {
  let note = "start";
  try {
    note = `made ${new Range(low, high).size()}`;
  } catch (e) {
    note = "failed";
  } finally {
    note += " done";
  }
  return note;
}
