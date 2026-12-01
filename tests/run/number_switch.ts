// `switch` on a number.

let calls: i32 = 0;

export function status(code: i32): string {
  switch (code) {
    case 200:
    case 201:
      return "ok";
    case -1:
      return "none";
    case 404: {
      const word = "missing";
      return word;
    }
    case 2147483647:
      return "last";
    case -2147483648:
      return "first";
    default:
      return "other";
  }
}

export function fractions(n: number): string {
  switch (n) {
    case 0:
      return "zero";
    case 1.5:
      return "one and a half";
    case -2.25:
      return "negative";
    case 1e21:
      return "huge";
    case 0.30000000000000004:
      return "sum";
    default:
      return "other";
  }
}

// Without a `default`, a number may match nothing.
export function counted(limit: i32): string {
  let out = "";
  for (let i: i32 = 0; i < limit; i++) {
    switch (i) {
      case 0:
        out += "a";
        break;
      case 1:
        continue;
      case 2:
        if (limit > 4) break;
        out += "b";
        break;
      case 3:
      default:
        out += "c";
    }
    switch (i) {
      case 5:
        out += "!";
    }
    out += ".";
  }
  return out;
}

export function kept(n: number): number {
  let total = 0;
  for (let i = 0; i < n; i++) {
    switch (i) {
      case 0:
        total += 1;
        break;
      case 2:
        total += 100;
        break;
      default:
        total += 10;
    }
  }
  return total;
}

export function narrowed(code: i32): i32 {
  const found: i32 | null = code > 0 ? code : null;
  if (found !== null) {
    switch (found) {
      case 1:
        calls += 1;
        break;
      case 2: {
        const grow = (): void => {
          calls += found;
        };
        grow();
        break;
      }
    }
  }
  return calls;
}
