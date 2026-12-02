// An error that nothing catches reaches the JavaScript that called the export, as an
// exception with the same name and message, and the module goes on working.

class Wallet {
  constructor(public balance: number) {
    if (balance < 0) {
      throw new RangeError(`negative start: ${balance}`);
    }
  }

  take(amount: number): number {
    if (amount > this.balance) {
      throw new Error(`short by ${amount - this.balance}`);
    }
    this.balance -= amount;
    return this.balance;
  }
}

export function root(n: number): number {
  if (n < 0) {
    throw new RangeError("no root of " + n);
  }
  return Math.sqrt(n);
}

export function label(n: number): string {
  if (n === 0) {
    throw new TypeError("zero has no label");
  }
  return "#" + n;
}

export function spend(start: number, amount: number): number {
  return new Wallet(start).take(amount);
}

export function check(flag: boolean): void {
  if (flag) {
    throw new Error("flagged");
  }
}

// Catches it: JS sees a value.
export function safe(n: number): string {
  try {
    return label(n);
  } catch (e) {
    return e instanceof Error ? e.name : "?";
  }
}

export function guarded(n: number): number {
  try {
    return root(n);
  } finally {
    // runs, then the error goes on
  }
}
