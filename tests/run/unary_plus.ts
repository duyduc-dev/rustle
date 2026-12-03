// `+x` turns text or a boolean into a number, as `Number(x)` does.

export function text(s: string): number {
  return +s;
}

export function flag(b: boolean): number {
  return +b;
}

export function same(n: number): number {
  return +n;
}

export function whole(n: i32): number {
  return +n;
}

export function mixed(a: string, b: string): number {
  return +a + +b;
}

export function negated(s: string): number {
  return -+s;
}

export function check(s: string): boolean {
  return !Number.isNaN(+s) && +s > 0;
}

export function fromParts(h: string, m: string): number {
  return +h * 60 + +m;
}
