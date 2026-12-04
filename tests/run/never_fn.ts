// `never`: a function that always throws. A call of it ends the path and fits any type.

function fail(message: string): never {
  throw new Error(message);
}

function positive(n: number): number {
  if (n > 0) return n;
  return fail("not positive");
}

function lookup(m: Map<string, number>, k: string): number {
  return m.get(k) ?? fail("missing " + k);
}

function sign(n: number): string {
  if (n > 0) return "+";
  if (n < 0) return "-";
  fail("zero");
}

class Guard {
  check(ok: boolean): number {
    if (!ok) this.stop("bad");
    return 1;
  }
  stop(why: string): never {
    throw new Error(why);
  }
}

export function checked(n: number): string {
  try {
    return `${positive(n)}`;
  } catch (e) {
    return "caught";
  }
}

export function found(k: string): string {
  const m = new Map<string, number>([["a", 1]]);
  try {
    return `${lookup(m, k)}`;
  } catch (e) {
    return e instanceof Error ? e.message : "?";
  }
}

export function signs(n: number): string {
  try {
    return sign(n);
  } catch (e) {
    return "zero!";
  }
}

export function guard(ok: boolean): number {
  try {
    return new Guard().check(ok);
  } catch (e) {
    return -1;
  }
}

function need(n: number | null): number {
  if (n === null) fail("null!");
  return n + 1;
}

export function narrowed(n: number): string {
  try {
    return `${need(n > 0 ? n : null)}`;
  } catch (e) {
    return "none";
  }
}

export function ternary(n: number): string {
  try {
    const v = n > 0 ? n : fail("nope");
    return `${v}`;
  } catch (e) {
    return "nope!";
  }
}
