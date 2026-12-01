// Exports that take and return values that may be `null` or `undefined`.

type Mode = "loud" | "quiet";

export function half(n: number | null): number | null { // stop: half
  return n === null ? null : n / 2;
}

export function next(n: i32 | undefined): i32 | undefined { // stop: next
  return n === undefined ? undefined : n + 1;
}

export function not_(flag: boolean | null): boolean | null { // stop: not
  return flag === null ? null : !flag;
}

export function shout(text: string | undefined): string | undefined { // stop: shout
  return text === undefined ? undefined : text.toUpperCase();
}

export function swap(mode: Mode | null): Mode | null { // stop: swap
  if (mode === null) {
    return null;
  }
  return mode === "loud" ? "quiet" : "loud";
}

export function optional(a?: i32, b?: number, c?: boolean, d?: string, e?: Mode): string { // stop: optional
  const first: string = a === undefined ? "-" : `${a}`;
  const second: string = b === undefined ? "-" : `${b}`;
  const third: string = c === undefined ? "-" : `${c}`;
  return `${first} ${second} ${third} ${d ?? "-"} ${e ?? "-"}`;
}

export function nullOr(a: number | null = 5, b: string | null = "b"): string { // stop: nullOr
  const first: string = a === null ? "null" : `${a}`;
  return `${first} ${b ?? "null"}`;
}

export function undefinedOr(a: i32 | undefined = 7): i32 | undefined { // stop: undefinedOr
  return a;
}

export function mixed(a: string | null, b: i32 = 2, c?: number, d: boolean = true): string { // stop: mixed
  const third: string = c === undefined ? "-" : `${c}`;
  return `${a ?? "null"} ${b} ${third} ${d}`;
}

// A parameter and the function may share a name.
export function same(same?: number): number | null {
  return same ?? null;
}

// Both kinds at once: one comes in, the other goes out.
export function turn(n: number | null): number | undefined {
  return n ?? undefined;
}
