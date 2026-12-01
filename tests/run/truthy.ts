// Values used as conditions, which JavaScript counts as true or false.

interface Item {
  name: string;
  next: Item | null;
  flag: boolean | null;
  count: i32 | null;
}

let made: i32 = 0;

function make(): Item {
  made++;
  return { name: "m", next: null, flag: null, count: made % 3 };
}

function maybe(n: i32): Item | null {
  return n > 0 ? make() : null;
}

function words(n: i32): string[] | undefined {
  return n > 1 ? [] : undefined;
}

export function numbers(x: number, y: number): string {
  let out = "";
  if (x) out += "x ";
  if (!y) out += "noty ";
  out += `${x ? 1 : 0}${!!y}${Boolean(x + y)}${x && y ? "both" : "not"}${x || y ? "one" : "none"}`;
  const z: number | null = x > 0 ? y : null;
  if (z) out += ` z=${z}`;
  else out += " noz";
  if (!(x - x)) out += " zero";
  return out;
}

export function wholes(n: i32): string {
  let out = "";
  let left = n;
  while (left) {
    out += left;
    left -= 1;
  }
  for (let k: i32 = n; k; k--) out += "*";
  const half: i32 | undefined = n > 2 ? n - 3 : undefined;
  if (half) out += ` half=${half}`;
  return `${out} ${!half} ${Boolean(n)}`;
}

export function texts(s: string, t: string): string {
  let out = "";
  if (s) out += "s";
  const maybeText: string | null = t.length > 0 ? t : s.length > 1 ? "" : null;
  if (maybeText) out += `[${maybeText}]`;
  const mode: "" | "on" = s === "on" ? "on" : "";
  if (mode) out += "on";
  return `${out} ${!s} ${!maybeText} ${s && t ? 1 : 0}`;
}

export function objects(n: i32): string {
  made = 0;
  const item = maybe(n);
  let out = "";
  if (item) out += item.name;
  if (!item) return `none ${made}`;
  item.next = maybe(n - 1);
  const next = item.next;
  if (next && next.name) out += next.name;
  if (item.flag) out += "never";
  item.flag = false;
  if (item.flag) out += "never";
  item.flag = n > 1;
  if (item.flag) out += "flag";
  const count = item.count;
  if (count) out += `count${count}`;
  if (make()) out += "made";
  if (maybe(n)?.name) out += "chain";
  const list = words(n);
  if (list) out += `list${list.length}`;
  const some = [n];
  if (some && item) out += "!";
  const map = new Map<string, i32>();
  map.set("a", 0);
  map.set("b", n);
  if (map.get("a") || !map.get("b") || map.get("c")) out += "?";
  if (map) out += map.size;
  console.assert(!!item.count, "count was", item.count);
  console.assert(Boolean(n - 1), "n was", n);
  return `${out} ${made}`;
}

export function shared(n: i32): i32 {
  let found: Item | null = null;
  let steps: i32 = 0;
  const take = (): void => {
    found = maybe(n - steps);
  };
  take();
  while (found) {
    steps++;
    take();
  }
  return steps;
}
