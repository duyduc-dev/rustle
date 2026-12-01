// Files that declare the same names, as TypeScript allows: functions,
// variables, classes, interfaces and unions.

import { Tag as PriceTag, describe as price, mark as priceMark, weigh } from "./same_names/price.ts";
import type { Item as Priced, Mark as PriceMark } from "./same_names/price.ts";
import { Tag as WeightTag, describe as weight, mark as weightMark } from "./same_names/weight.ts";
import type { Item as Weighed, Mark as WeightMark } from "./same_names/weight.ts";

const unit: i32 = 1;
let calls: i32 = 0;

// The file that is built has a `Tag` and a `helper` of its own too.
class Tag {
  id: i32 = unit;
}

interface Item { name: string; }

function helper(item: Item): string {
  calls++;
  return `${item.name} #${calls}`;
}

export function labels(n: i32): string {
  return `${price(n)}, ${price(n, 3)}, ${weight(n)}, ${helper({ name: "box" })}`;
}

export function items(n: i32): i32 {
  const own: Item = { name: "x" };
  const priced: Priced = { amount: n };
  const weighed: Weighed = { grams: n + 1, heavy: false };
  console.log(own, priced, weighed);
  return priced.amount + weighed.grams;
}

export function tags(): string {
  const own: Tag = new Tag();
  const priced: PriceTag = new PriceTag();
  const weighed: WeightTag = new WeightTag();
  priced.next = new PriceTag();
  console.log(own, priced, weighed, [weighed]);
  return `${own.id} ${priced.text} ${weighed.grams}`;
}

export function marks(n: i32, size: string): string {
  const priced: PriceMark = priceMark(n);
  const weighed: WeightMark = weightMark(size);
  console.log(priced, weighed);
  return `${priced.kind} ${weigh(priced)} ${weighed.kind} ${weighed.size}`;
}

export function mapped(n: i32): string {
  const sizes: i32[] = [n, n + 1];
  return sizes.map(weight).join("; ");
}
