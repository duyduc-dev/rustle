// `readonly` arrays: read like any other, and never changed through that type.

interface Basket {
  items: readonly string[];
}

class Scores {
  held: ReadonlyArray<number>;
  constructor(held: readonly number[]) {
    this.held = held;
  }
}

function total(values: readonly number[]): number {
  let sum = 0;
  for (const value of values) sum += value;
  return sum;
}

function describe(values: readonly number[]): string {
  const doubled = values.map((n: number): number => n * 2);
  const copy = values.slice();
  copy.sort((a: number, b: number): number => a - b);
  const longer = values.concat(values);
  longer.push(1);
  const spread = [...values, 7];
  spread.reverse();
  let pairs = "";
  for (const [i, v] of values.entries()) pairs += `${i}:${v};`;
  const found = values.find((n: number): boolean => n > 2);
  const big = values.filter((n: number): boolean => n > 1);
  big.pop();
  return `${doubled.join()} ${copy.join()} ${longer.join()} ${spread.join()} ${pairs} ${found ?? -1} ${big.join()} ${values.indexOf(3)} ${values.includes(2)} ${values.at(-1) ?? 0} ${values.length} ${values.join("|")} ${total(values)}`;
}

// A `readonly` name for an array sees what others change.
export function views(n: i32): string {
  const items: number[] = [1, 2, 3];
  const view: readonly number[] = items;
  const maybe: readonly number[] | null = n > 0 ? items : null;
  const rows: number[][] = [items, [n]];
  const list: readonly (readonly number[])[] = [items, view, [4]];
  const flat = list.flatMap((row: readonly number[]): readonly number[] => row);
  flat.push(5);
  const joined = rows.flat();
  const held = new Scores(items);
  const basket: Basket = { items: ["b", "a"] };
  const names = [...basket.items];
  names.sort((a: string, b: string): number => a.localeCompare(b));
  const byName = new Map<string, readonly number[]>();
  byName.set("one", items);
  const unique = new Set<number>(view);
  items.push(n);
  rows[1][0] += 1;
  console.log(view, maybe, held.held, basket, list);
  console.table(basket.items);
  return `${describe(view)} / ${flat.join()} ${joined.join()} ${names.join()} ${basket.items.join()} ${byName.get("one")?.length ?? 0} ${unique.size} ${maybe?.length ?? -1}`;
}

export function read(values: readonly number[]): string {
  return describe(values);
}

export function words(values: ReadonlyArray<string>): string {
  return values.map((word: string): string => word.toUpperCase()).join("+");
}

export const flags = (values: readonly boolean[]): i32 =>
  values.filter((flag: boolean): boolean => flag).length;

export function same(values: readonly number[]): readonly number[] {
  return values;
}

export function fresh(values: readonly i32[]): readonly i32[] {
  return values.concat([1]);
}

function either(values?: readonly number[], more: readonly number[] = [9]): number {
  return total(values ?? []) + total(more);
}

export function optional(a: number[], given: boolean): number {
  return given ? either(a, a) : either();
}

// One array for two parameters, in both orders: what the changeable one does is
// written back, and the other name sees it.
export function seenFirst(view: readonly number[], items: number[]): string {
  const before = view.join();
  items.push(100);
  items[0] = -1;
  return `${before} ${view.join()}`;
}

export function changedFirst(items: number[], view: readonly number[]): string {
  items.reverse();
  items.push(100);
  return view.join();
}

export function between(a: readonly string[], items: string[], b: readonly string[]): string {
  items.push("new");
  return `${a.join()} ${b.join()}`;
}

export function twice(a: readonly number[], b: readonly number[]): number {
  return total(a) * 1000 + total(b);
}

let kept: readonly number[] = [];

export function keep(values: readonly number[]): number { // stop: keep
  kept = values;
  return kept.length;
}
