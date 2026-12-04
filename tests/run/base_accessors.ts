// Getters and setters in a class that others extend, and in an interface.

abstract class Account {
  protected balance = 0;
  constructor(public readonly id: string) {}
  abstract fee(): number;
  get amount(): number {
    return this.balance;
  }
  get label(): string {
    return `${this.id}:${this.balance}`;
  }
  set limit(n: number) {
    this.cap = Math.max(0, n);
  }
  get limit(): number {
    return this.cap;
  }
  private cap = 100;
  deposit(n: number): void {
    this.balance += n - this.fee();
  }
}

class Checking extends Account {
  fee(): number {
    return 1;
  }
}

class Savings extends Account {
  fee(): number {
    return 0;
  }
  get label(): string {
    return "S-" + this.id;
  }
}

interface Measured {
  readonly amount: number;
  limit: number;
}

function show(a: Account): string {
  return `${a.label} ${a.amount} ${a.limit}`;
}

function limited(m: Measured, n: number): number {
  m.limit = n;
  return m.amount + m.limit;
}

export function bank(n: number): string {
  const a = new Checking("c");
  const b = new Savings("s");
  a.deposit(n);
  b.deposit(n);
  const accounts: Account[] = [a, b];
  accounts[0].limit = n - 50;
  return accounts.map(show).join(" | ");
}

class Gauge implements Measured {
  private v = 7;
  private cap = 0;
  get amount(): number {
    return this.v;
  }
  get limit(): number {
    return this.cap;
  }
  set limit(n: number) {
    this.cap = n * 2;
  }
}

export function gauge(n: number): number {
  return limited(new Gauge(), n);
}
