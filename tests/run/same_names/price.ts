// Every name at the top of this file is used in `weight.ts` too.

const unit: string = "$";
let calls: i32 = 0;

export interface Dot { kind: "dot"; x: i32; }
export interface Dash { kind: "dash"; y: i32; }
export type Mark = Dot | Dash;
export interface Item { amount: i32; }

export class Tag {
  text: string = unit;
  next: Tag | null = null;
}

function helper(item: Item): string {
  calls++;
  return `${unit}${item.amount} (${calls})`;
}

function depth(n: i32): i32 {
  return n <= 0 ? 0 : depth(n - 1) + 1;
}

export function describe(amount: i32, scale: i32 = unit.length): string {
  return `${helper({ amount: amount * scale })} ${depth(amount)}`;
}

export function mark(n: i32): Mark {
  return n > 0 ? { kind: "dot", x: n } : { kind: "dash", y: 0 - n };
}

export function weigh(value: Mark): i32 {
  switch (value.kind) {
    case "dot":
      return value.x;
    case "dash":
      return value.y;
  }
}
