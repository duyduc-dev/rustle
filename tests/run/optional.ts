// `?.`, before `??`, beside `===`, and as a statement.

interface Item {
  id: i32;
  name: string;
  next: Item | null;
  tags: string[];
}

class Counter {
  count: i32 = 0;
  note: string | null = null;
  child: Counter | null = null;
  bump(by: i32): i32 {
    this.count += by;
    return this.count;
  }
  log(into: string[]): void {
    into.push(`count ${this.count}`);
  }
  find(id: i32): Counter | null {
    return id === 0 ? this : this.child?.find(id - 1) ?? null;
  }
}

function chain(length: i32): Item | null {
  let head: Item | null = null;
  for (let i: i32 = 0; i < length; i++) {
    head = { id: i, name: `n${i}`, next: head, tags: [`t${i}`] };
  }
  return head;
}

function shown(value: string | null): string {
  return value ?? "none";
}

export function read(length: i32): string {
  const head: Item | null = chain(length);
  const id: i32 = head?.id ?? -1;
  const second: string = head?.next?.name ?? "no second";
  const third: string | null = head?.next?.next?.name ?? null;
  const rest: i32 = head?.next?.tags.length ?? 0;
  const upper: string = head?.name.toUpperCase() ?? "";
  const first: string = head?.tags[0] ?? "-";
  const joined: string = head?.tags.join("+") ?? "-";
  return `${id} ${second} ${shown(third)} ${rest} ${upper} ${first} ${joined}`;
}

export function compare(length: i32): string {
  const head: Item | null = chain(length);
  const wanted: i32 = 2;
  const items: (Item | null)[] = [head, null];
  let found: i32 = 0;
  for (const item of items) {
    if (item?.id === wanted) {
      found++;
    }
    if (item?.next?.name !== "n0") {
      found += 10;
    }
  }
  return `${head?.id === 2} ${head?.name === "n0"} ${head?.next?.id !== 1} ${"n1" === head?.name} ${found}`;
}

export function calls(n: i32): string {
  const log: string[] = [];
  const full: Counter = new Counter();
  full.child = new Counter();
  const maybe: Counter | null = n > 0 ? full : null;
  maybe?.bump(n);
  maybe?.log(log);
  maybe?.child?.log(log);
  full.child?.child?.log(log);
  const bumped: i32 = maybe?.bump(1) ?? -5;
  const deeper: i32 = maybe?.child?.bump(2) ?? -6;
  const note: string = maybe?.note ?? "quiet";
  const found: i32 = full.find(n % 3)?.count ?? -7;
  // Arguments are worked out only if the call happens.
  let asked: i32 = 0;
  const ask: () => i32 = (): i32 => {
    asked++;
    return asked;
  };
  maybe?.bump(ask());
  full.child?.child?.bump(ask());
  return `${log.join(",")} ${bumped} ${deeper} ${note} ${found} ${asked} ${full.count}`;
}

let current: Counter | null = null;

export function stored(n: i32): i32 {
  if (n > 0) {
    current = new Counter();
  }
  current?.bump(n);
  return current?.count ?? -1;
}
