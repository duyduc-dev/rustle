// `#name` members are `private` ones: nothing outside the class can use them.

class Account {
  #balance: number = 0;
  static #opened: number = 0;
  readonly #owner: string;

  constructor(owner: string, start: number) {
    this.#owner = owner;
    this.#balance = start;
    Account.#opened++;
  }

  #check(amount: number): boolean {
    return amount > 0 && amount <= this.#balance;
  }

  withdraw(amount: number): number {
    if (this.#check(amount)) {
      this.#balance -= amount;
    }
    return this.#balance;
  }

  deposit(amount: number): void {
    this.#balance += amount;
  }

  get summary(): string {
    return this.#owner + ":" + this.#balance;
  }

  static get opened(): number {
    return Account.#opened;
  }
}

export function run(start: number, take: number): string {
  const a = new Account("ann", start);
  a.deposit(10);
  a.withdraw(take);
  const b = new Account("bob", 1);
  b.withdraw(5);
  return a.summary + "|" + b.summary + "|" + Account.opened;
}
