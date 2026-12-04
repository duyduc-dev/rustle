// `switch (true)`: the first `case` whose condition holds runs.

export function grade(n: number): string {
  switch (true) {
    case n >= 90:
      return "A";
    case n >= 80:
      return "B";
    case n < 0 || n > 100:
      return "invalid";
    default:
      return "C";
  }
}

export function sign(n: number): number {
  let out = 0;
  switch (true) {
    case n > 0:
      out = 1;
      break;
    case n < 0:
      out = -1;
      break;
  }
  return out;
}

export function inLoop(a: number[]): number {
  let total = 0;
  for (const x of a) {
    switch (true) {
      case x < 0:
        continue;
      case x > 100:
        break;
      default:
        total += x;
    }
  }
  return total;
}

export function blocks(s: string): string {
  switch (true) {
    case s.length === 0: {
      const e = "empty";
      return e;
    }
    case s.startsWith("a"):
      return "starts a";
  }
  return "other";
}
