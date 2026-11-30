// Numbers from text and text from numbers.

export function convert(s: string): number {
  return Number(s);
}

export function float(s: string): number {
  return parseFloat(s);
}

export function integer(s: string): number {
  return parseInt(s);
}

export function based(s: string, radix: number): number {
  return parseInt(s, radix);
}

export function alsoByName(s: string): string {
  return `${Number.parseInt(s)} ${Number.parseInt(s, 16)} ${Number.parseFloat(s)}`;
}

export function fixed(x: number, digits: number): string {
  return x.toFixed(digits);
}

export function whole(x: number): string {
  return x.toFixed();
}

export function written(x: number, i: i32, b: boolean): string {
  return x.toString() + " " + i.toString() + " " + b.toString() + " " + i.toFixed(2);
}

export function kinds(x: number): string {
  return `${isNaN(x)} ${isFinite(x)} ${Number.isNaN(x)} ${Number.isFinite(x)} ${Number.isInteger(x)} ${Number.isSafeInteger(x)}`;
}

export function others(b: boolean, i: i32): number {
  return Number(b) * 10 + Number(i) + Number(2.5);
}

export function limits(): string {
  return `${Number.MAX_SAFE_INTEGER} ${Number.MIN_SAFE_INTEGER} ${Number.EPSILON}`;
}

// What a page would do with what someone typed.
export function total(list: string): string {
  let sum: number = 0;
  let bad: i32 = 0;
  for (const part of list.split(",")) {
    const value: number = Number(part);
    if (part.trim() === "" || Number.isNaN(value)) {
      bad++;
    } else {
      sum += value;
    }
  }
  return `${sum.toFixed(2)} (${bad} not numbers)`;
}
