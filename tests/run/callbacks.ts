// Arrow functions that leave out their types.

interface Item {
  name: string;
  id: i32;
  price: number;
  mode: "on" | "off";
  tags: string[];
}

let seen: string = "";

// With nothing to tell it, a parameter writes its type; the result may be left.
const twice = (n: number) => n * 2;
const shout = (word: string) => {
  const loud = word.toUpperCase();
  return `${loud}!`;
};

function build(n: i32): Item[] {
  const items: Item[] = [];
  for (let i: i32 = 0; i < n; i++) {
    items.push({ name: `i${i}`, id: i, price: i * 1.5, mode: i % 2 === 0 ? "on" : "off", tags: [`t${i}`] });
  }
  return items;
}

function apply(items: i32[], f: (value: i32) => i32): i32[] {
  return items.map(f);
}

export function arrays(n: i32): string {
  const items = build(n);
  const names = items.map((item) => item.name);
  const modes = items.map((item) => item.mode);
  // A whole number makes a `number`, unless an `i32` is wanted.
  const loose = items.map((item) => item.id);
  const ids: i32[] = items.map((item) => item.id);
  const positions = items.map((skipped, at) => at * 1000000000);
  const dear = items.filter((item) => item.price > 2);
  const found = items.find((item) => item.id === 2);
  const some = items.some((item, at) => at === item.price);
  const every = items.every((item) => item.price >= 0);
  const where = items.findIndex((item) => item.name === "i1");
  const last = items.findLast((item) => item.id < 2);
  const lengths = names.map((name) => name.length);
  const tags = items.flatMap((item) => item.tags);
  const parts = items.map(({ name, price }) => `${name}:${price}`);
  const rows = items.map((item) => [item.id, item.id + 1]);
  items.sort((a, b) => b.id - a.id);
  names.sort((a, b) => a.localeCompare(b));
  return `${names.join()} ${modes.join()} ${loose.join()} ${ids.join()} ${positions.join()} ${dear.length} ${found?.name ?? "-"} ${some} ${every} ${where} ${last?.id ?? -1} ${lengths.join()} ${tags.join()} ${parts.join()} ${rows.length} ${items.map((item) => item.name).join()}`;
}

export function totals(n: i32): string {
  const items = build(n);
  const total = items.reduce((sum, item) => sum + item.price, 0);
  const ids: i32 = items.reduce((sum, item) => sum + item.id, 0);
  const joined = items.reduce((text, item, at) => `${text}${at}${item.name},`, "");
  const counted = items.reduceRight((sum, item) => sum + item.id, 0.5);
  const typed = items.reduce((sum: i32, item) => sum + item.id, 10);
  return `${total} ${ids} ${joined} ${counted} ${typed}`;
}

export function effects(n: i32): string {
  seen = "";
  const items = build(n);
  const kept: string[] = [];
  let sum = 0;
  items.forEach((item) => kept.push(item.name));
  items.forEach((item) => (sum += item.price));
  items.forEach((item, at) => {
    if (at === 0) return;
    seen += item.name;
  });
  items.forEach((item) => console.log(item.name));
  const byName = new Map<string, Item>();
  for (const item of items) byName.set(item.name, item);
  byName.forEach((item, name) => (seen += `${name}=${item.id};`));
  const ids = new Set<i32>(items.map((item) => item.id));
  ids.forEach((id) => (seen += id));
  return `${kept.join()} ${sum} ${seen}`;
}

export function values(n: i32): string {
  const wholes: i32[] = [n, n + 1];
  const added = apply(wholes, (value) => value + 1);
  const op: (a: number, b: number) => number = (a, b) => a * b + n;
  const later: () => string = () => `${n}`;
  const adder = (by: number) => (value: number) => value + by;
  const nothing = () => {
    seen += "n";
  };
  nothing();
  const pick = (flag: boolean) => {
    if (flag) return "yes";
    return "no";
  };
  const sign = (value: number) => {
    switch (value) {
      case 0:
        return "zero";
      default:
        return value > 0 ? "plus" : "minus";
    }
  };
  const maybe = (value: i32): i32 | null => (value > 0 ? value : null);
  const found = wholes.map((value) => maybe(value));
  return `${twice(n)} ${shout("a")} ${added.join()} ${op(2, 3)} ${later()} ${adder(n)(1)} ${pick(n > 1)} ${sign(n - 1)} ${found.join()}`;
}
