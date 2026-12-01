// Optional properties and parameters, and `T | undefined`.

interface Options {
  name: string;
  size?: i32;
  label?: string;
  ready?: boolean;
  child?: Options;
}

interface Node_ {
  value: i32;
  next?: Node_;
}

class Account {
  owner: string;
  note?: string;
  limit?: i32 = 10;
  last: i32 | undefined = undefined;

  constructor(owner: string, note?: string) {
    this.owner = owner;
    if (note !== undefined) {
      this.note = note;
    }
  }

  spend(amount: i32, reason?: string): string {
    const limit: i32 = this.limit ?? 0;
    this.last = amount > limit ? undefined : amount;
    return `${this.owner} ${amount} ${reason ?? "-"} ${this.last ?? -1}`;
  }
}

interface Tag {
  kind: "tag";
  text?: string;
}

interface Mark {
  kind: "mark";
  text?: string;
}

function half(n: i32): i32 | undefined {
  if (n % 2 !== 0) {
    return undefined;
  }
  return n / 2 > 0 ? toI32(n / 2) : 0;
}

function describe(options: Options): string {
  const size: i32 | undefined = options.size;
  let out: string = options.name;
  if (size !== undefined) {
    out += ` size ${size + 1}`;
  }
  if (options.size === undefined) {
    out += " no size";
  }
  const label: string = options.label ?? "none";
  const inner: string = options.child?.name ?? "alone";
  const deep: i32 = options.child?.child?.size ?? -1;
  return `${out} ${label} ${inner} ${deep} ${options.ready ?? false}`;
}

export function literals(n: i32): string {
  const bare: Options = { name: "bare" };
  const full: Options = { name: "full", size: n, label: "L", ready: true, child: bare };
  const cleared: Options = { name: "cleared", size: undefined, label: undefined };
  console.log(bare, full, cleared);
  console.log([bare, cleared]);
  full.size = undefined;
  bare.label = "late";
  cleared.child = full;
  console.log(bare, full, cleared);
  return `${describe(bare)} | ${describe(full)} | ${describe(cleared)}`;
}

export function spreading(n: i32): string {
  const defaults: Options = { name: "d", size: 1, label: "from defaults", ready: false };
  const none: Options = { name: "none" };
  const some: Options = { name: "some", size: n };
  const blank: Options = { name: "blank", size: undefined, label: undefined };
  const a: Options = { ...defaults, ...none };
  const b: Options = { ...defaults, ...some };
  const c: Options = { ...defaults, ...blank };
  const d: Options = { label: "written first", ...none, name: "d" };
  const e: Options = { ...none, ...none, size: undefined };
  const f: Options = { ready: true, ...blank, ...none };
  // Not d, e and f: JS lists properties in the order they came, tsrs as declared.
  console.log(a, b, c);
  return [a, b, c, d, e, f].map((o: Options): string => describe(o)).join(" | ");
}

export function chains(n: i32): string {
  let head: Node_ | undefined = undefined;
  for (let i: i32 = 0; i < n; i++) {
    const node: Node_ = { value: i };
    if (head !== undefined) {
      node.next = head;
    }
    head = node;
  }
  let out: string = "";
  let at: Node_ | undefined = head;
  let total: i32 = 0;
  while (at !== undefined) {
    total = (total + at.value) % 1000;
    if (at.value < 5) {
      out += `${at.value};`;
    }
    at = at.next;
  }
  console.log(head?.next?.next ?? undefined);
  return `${out} ${total} ${head?.value ?? -1} ${head?.next?.value ?? -2}`;
}

export function params(n: i32): string {
  const account: Account = new Account("ann");
  const noted: Account = new Account("bo", `n${n}`);
  console.log(account, noted);
  const first: string = account.spend(n);
  const second: string = noted.spend(n, "tea");
  noted.note = undefined;
  noted.limit = undefined;
  console.log(account, noted);
  return `${first} | ${second} | ${noted.spend(n)} | ${account.note ?? "x"} ${account.limit ?? 0}`;
}

export function values(n: i32): string {
  const found: i32 | undefined = half(n);
  console.log(found, undefined, half(n + 1));
  let kept: i32 | undefined = undefined;
  kept ??= found;
  const text: string | undefined = n > 0 ? "yes" : undefined;
  const counts: Map<string, i32> = new Map<string, i32>();
  counts.set("a", n);
  const got: i32 | undefined = counts.get("a") ?? undefined;
  const missing: i32 | undefined = counts.get("b") ?? undefined;
  const items: i32[] = [1, 2, 3];
  const at: i32 | undefined = items.find((v: i32): boolean => v === n) ?? undefined;
  const last: i32 | undefined = items.at(n) ?? undefined;
  console.log(kept, text, got, missing, at, last);
  const same: boolean = found === kept;
  const typed: boolean = typeof text === "string";
  return `${found ?? -1} ${kept ?? -1} ${text ?? "no"} ${got === n} ${missing === undefined} ${at !== undefined} ${same} ${typed}`;
}

export function tagged(n: i32): string {
  const items: (Tag | Mark)[] = [{ kind: "tag", text: "a" }, { kind: "mark" }, { kind: "tag", text: undefined }];
  console.log(items);
  let out: string = "";
  for (const item of items) {
    const text: string | undefined = item.text;
    out += `${item.kind}:${text ?? "?"} ${item.text === undefined} `;
  }
  return out + n;
}

export function destructured(n: i32): string {
  const source: Options = { name: "s", size: n };
  const { name, size, label }: Options = source;
  let copy: Options = { name: name, size: size, label: label };
  console.log(copy);
  return `${name} ${size ?? -1} ${label ?? "-"}`;
}
