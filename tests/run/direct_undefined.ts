// `get`, `find`, `at` and `?.` giving `T | undefined` where it stands.

interface Item {
  id: i32;
  name: string;
  note?: string;
  next: Item | null;
  tag: string | null;
}

let seen: string = "";

function remember(item: Item | undefined): string {
  if (item === undefined) {
    return "none";
  }
  seen += item.name;
  return item.name;
}

function build(n: i32): Item[] {
  const items: Item[] = [];
  for (let i: i32 = 0; i < n; i++) {
    items.push({ id: i, name: `item${i}`, next: i > 0 ? items[i - 1] : null, tag: i % 2 === 0 ? "even" : null });
  }
  return items;
}

function first(items: Item[], id: i32): Item | undefined {
  return items.find((item: Item): boolean => item.id === id);
}

export function lookups(n: i32): string {
  seen = "";
  const items: Item[] = build(n);
  const byName: Map<string, Item> = new Map<string, Item>();
  const counts: Map<string, i32> = new Map<string, i32>();
  for (const item of items) {
    byName.set(item.name, item);
    counts.set(item.name, item.id * 2);
  }
  const one: Item | undefined = byName.get("item1");
  const gone: Item | undefined = byName.get("nothing");
  const count: i32 | undefined = counts.get("item2");
  const third: Item | undefined = first(items, 3);
  const last: Item | undefined = items.findLast((item: Item): boolean => item.id < 4);
  const at: Item | undefined = items.at(-1);
  const past: Item | undefined = items.at(100);
  const letter: string | undefined = "abc".at(n);
  console.log(count, letter, gone, counts.get("item0"), "xy".at(0), items.at(50));
  const out: string = `${remember(one)} ${remember(gone)} ${remember(third)} ${remember(last)} ${remember(at)} ${remember(past)}`;
  const same: boolean = byName.get("item1") === one;
  const missing: boolean = byName.get("zzz") === undefined;
  const two: boolean = counts.get("item1") === 2;
  const both: boolean = counts.get("zz") === counts.get("yy");
  if (count !== undefined) {
    seen += count + 1;
  }
  return `${out} ${same} ${missing} ${two} ${both} ${count ?? -1} ${letter ?? "-"} ${seen}`;
}

export function chains(n: i32): string {
  const items: Item[] = build(n);
  const head: Item | undefined = items.at(-1);
  const name: string | undefined = head?.name;
  const id: i32 | undefined = head?.id;
  const note: string | undefined = head?.note;
  const found: string | undefined = items.find((item: Item): boolean => item.id === 2)?.name;
  console.log(head?.name, head?.id, items.at(0)?.next ?? null, id);
  let deep: i32 | undefined = items.at(1)?.id;
  deep ??= 99;
  const isOne: boolean = head?.id === 1;
  const gone: boolean = head?.name === undefined;
  const length: i32 | undefined = head?.name.length;
  const words: (string | null)[] = items.map((item: Item): string | null => item.tag);
  return `${name ?? "-"} ${id ?? -1} ${note ?? "-"} ${found ?? "-"} ${deep} ${isOne} ${gone} ${length ?? 0} ${words.join()}`;
}

// Where the answer could be `null` or `undefined`, a fallback is still needed.
export function either(n: i32): string {
  const items: Item[] = build(n);
  const tags: Map<string, string | null> = new Map<string, string | null>();
  tags.set("a", null);
  tags.set("b", "bee");
  const a: string = tags.get("a") ?? "none";
  const b: string | null = tags.get("b") ?? null;
  const c: string | undefined = tags.get("c") ?? undefined;
  const d: string | undefined = tags.get("a") ?? undefined;
  const e: boolean = tags.get("b") === "bee";
  const loose: (string | null)[] = [null, "x"];
  const f: string = loose.at(0) ?? "empty";
  const g: string | null = loose.find((v: string | null): boolean => v === null) ?? null;
  const h: string = items.at(0)?.tag ?? "untagged";
  const i: boolean = items.at(0)?.tag === "even";
  const j: string | null = items.at(n)?.tag ?? null;
  console.log(a, b, c, d, f, g, j);
  return `${a} ${b ?? "-"} ${c ?? "-"} ${d ?? "-"} ${e} ${f} ${g === null} ${h} ${i} ${j === null}`;
}
