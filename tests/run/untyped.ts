// Variables without a type annotation: each gets the type of its first value.

interface Item { name: string; count: i32; tone: "a" | "b"; }
class Node1 { next: Node1 | null = null; value: i32 = 1; }

const limit = 3;
const greeting = "hi";
let total = 0;
let label = greeting;
const words = ["b", "a"];
const doubled = words.length * 2;
const seen = new Map<string, i32>();
const square = (n: number): number => n * n;

function take(mode: "on" | "off"): string {
  return mode;
}

function whole(n: i32): i32 {
  return n;
}

export function numbers(n: number): string {
  const text = "abc";
  // A whole number from a value makes a `number`, which does not overflow.
  const size = text.length;
  let big = size * 1000000000;
  big += 0.5;
  let half = n / 2;
  const sizes = [text.length, 2.5, text.length];
  sizes.push(0.25);
  let sum = 0;
  for (let i = 0; i < sizes.length; i++) sum += sizes[i];
  for (const value of sizes) sum += value;
  const items: i32[] = [7, 8, 9];
  const last = items.find((item: i32): boolean => item > n);
  let at = items.indexOf(8);
  at -= 0.5;
  return `${size} ${big} ${half} ${sum} ${last ?? -1} ${at} ${doubled} ${limit + total}`;
}

export function texts(word: string): string {
  const on = "on";
  const either = word.length > 2 ? "on" : "off";
  let changing = on;
  changing = word;
  let other = either;
  other += "!";
  let copied = label;
  copied = word;
  const parts = word.split(",");
  const joined = parts.join("|");
  const first = parts[0];
  const upper = first.toUpperCase();
  return `${take(on)} ${take(either)} ${changing} ${other} ${copied} ${joined} ${upper} ${greeting}`;
}

export function objects(n: i32): string {
  const item: Item = { name: "x", count: n, tone: "a" };
  const same = item;
  same.count += 1;
  const name = item.name;
  const count = item.count;
  const tone = item.tone;
  const node = new Node1();
  let next = node.next;
  next = new Node1();
  node.next = next;
  const list = [item, same];
  let found = list.find((one: Item): boolean => one.count > 0);
  seen.set(name, count < 0 ? 0 : 1);
  const copy = [...words, name];
  copy.reverse();
  const twice = square;
  console.log(count, list.length, [count, count], copy);
  return `${name} ${count} ${tone} ${node.next?.value ?? 0} ${found?.name ?? "-"} ${twice(count)} ${seen.size}`;
}

export function looping(n: i32): i32 {
  let result: i32 = 0;
  // Written, so this counter stays an `i32`.
  for (let i: i32 = 0; i < n; i++) result += whole(i);
  for (let i = 0; i < n; i++) {
    const step = 1;
    total += step;
    total -= step;
  }
  return result;
}

export function narrowed(n: i32): string {
  let maybe = n > 0 ? words[0] : words[1];
  const items = [1, 2, 3];
  let picked = items.pop();
  picked += n;
  const both = items.length > 0 && n > 0;
  const nothing = items.find((item: number): boolean => item > 10);
  if (nothing === undefined) maybe += "?";
  return `${maybe} ${picked} ${both}`;
}
