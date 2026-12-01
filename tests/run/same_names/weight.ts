const unit: string = "kg";
let calls: i32 = 100;

export interface Dot { kind: "dot"; size: string; }
export interface Dash { kind: "dash"; size: string; }
export type Mark = Dot | Dash;
export interface Item { grams: i32; heavy: boolean; }

export class Tag {
  grams: i32 = unit.length;
}

function helper(item: Item): string {
  calls += 10;
  return `${item.grams}${unit} ${item.heavy} (${calls})`;
}

function depth(n: i32): string {
  return n === 0 ? unit : depth(n - 1) + ".";
}

export function describe(grams: i32): string {
  if (grams < 0) throw new Error("nothing weighs less than nothing"); // stop: weight
  return `${helper({ grams, heavy: grams > 10 })} ${depth(grams % 5)}`;
}

export function mark(size: string): Mark {
  return size === "" ? { kind: "dash", size: unit } : { kind: "dot", size };
}
