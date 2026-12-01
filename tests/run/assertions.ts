// `!`, `as` and `as const`. TypeScript only believes them; tsrs looks.

interface Item {
  name: string;
  next: Item | null;
}

function take(mode: "on" | "off"): string {
  return mode;
}

function build(n: i32): Item | null {
  return n > 0 ? { name: `i${n}`, next: build(n - 1) } : null;
}

export function present(n: i32): string {
  const head = build(n + 1)!;
  const names: string[] = [];
  let current: Item | null = head;
  while (current) {
    names.push(current!.name);
    current = current.next;
  }
  const byName = new Map<string, i32>();
  byName.set("a", n);
  const counted: i32 = byName.get("a")!;
  const found = names.find((name) => name === "i1")!;
  const words: (string | null)[] = ["x"];
  const first = words.at(0)!;
  const sure: i32 = counted!;
  head!.name = "head";
  return `${names.join()} ${counted + sure} ${found} ${first} ${head.name} ${head.next?.name ?? "-"}`;
}

export function asserted(n: i32): string {
  const wide = n as number;
  const half = (n as number) / 2;
  const maybe = build(n) as Item | null;
  const item = build(n + 1) as Item;
  const list = [] as i32[];
  list.push(n);
  const either = n as number | string;
  const kind = typeof either === "number" ? "n" : "s";
  const mode = "on" as const;
  const words = "off" as "on" | "off";
  const text = mode as string;
  return `${wide} ${half} ${maybe?.name ?? "-"} ${item.name} ${list.join()} ${kind} ${take(mode)} ${take(words)} ${text}`;
}

export function none(n: i32): string {
  const item = build(n)!; // stop: none
  return item.name;
}

export function asNone(n: i32): string {
  const item = build(n) as Item; // stop: as
  return item.name;
}
