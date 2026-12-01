// `a || b` as a value, `_` as a name, and `String(x)`.

interface Item {
  name: string;
  count: i32;
}

let seen: string = "";

function note(value: string): string {
  seen += `<${value}>`;
  return value;
}

function maybe(n: i32): Item | null {
  return n > 0 ? { name: n > 2 ? "" : `item${n}`, count: n - 1 } : null;
}

export function texts(a: string, b: string): string {
  seen = "";
  const first = a || "none";
  const chain = note(a) || note(b) || note("last");
  const held: string | null = b.length > 1 ? b : null;
  const from = held || a || "?";
  const kept: string | null = held || null;
  const mode: "on" | "off" = a === "on" ? "on" : "off";
  const word = a || mode;
  return `${first} ${chain} ${from} ${kept ?? "-"} ${word} ${seen}`;
}

export function numbers(a: number, n: i32): string {
  const wide: i32 | null = n > 0 ? n : null;
  const x = a || 7;
  const y: number = wide || a;
  const z: i32 = wide || n || 5;
  const w = n || a || -1;
  return `${x} ${y} ${z} ${w}`;
}

export function objects(n: i32): string {
  seen = "";
  const fallback: Item = { name: "spare", count: 0 };
  const item = maybe(n) || fallback;
  const name = item.name || "unnamed";
  const found = maybe(n);
  const count = (found !== null && found.count > 1) || n > 3;
  const either: Item | null = maybe(n) || maybe(n - 1);
  const list: i32[] | null = n > 1 ? [n] : null;
  const all = list || [0, 0];
  const deep = found?.name || note("deep");
  return `${item.name} ${name} ${count} ${either?.name ?? "-"} ${all.join()} ${deep} ${seen}`;
}

export function underscores(n: i32): string {
  const items = [n, n + 1, n + 2];
  const places = items.map((_, at) => at);
  let _ = 0;
  for (const value of items) _ += value;
  const ignore = (_: number, kept: number) => kept;
  return `${places.join()} ${_} ${ignore(1, 2)}`;
}

export function made(n: number, flag: boolean): string {
  const items = [1, 2];
  return String(n) + "|" + String(flag) + "|" + String("x") + "|" + String() + "|" + String(items.length * n);
}
