// `throw` that is caught, and one that is not.

function check(n: i32): i32 {
  if (n < 0) {
    throw new RangeError(`negative: ${n}`); // stop: negative
  }
  if (n === 0) {
    throw new Error("zero"); // stop: zero
  }
  return n * 2;
}

function twice(n: i32): i32 {
  return check(n) + check(n - 1);
}

export function safe(n: i32): string {
  try {
    return "ok " + twice(n);
  } catch (e) {
    if (e instanceof RangeError) {
      return "range " + e.message;
    }
    if (e instanceof Error) {
      return e.name + ": " + e.message;
    }
    return "?";
  }
}

export function after(n: i32): i32 {
  let total: i32 = 0;
  for (let i: i32 = n; i > -2; i--) {
    try {
      total += check(i);
    } catch (e) {
      total += 100;
    }
  }
  return total;
}

export function rethrow(n: i32): i32 {
  try {
    return check(n);
  } catch (e) {
    throw new TypeError("again: " + (e as Error).message); // stop: again
  }
}

export function uncaught(n: i32): i32 {
  return twice(n); // the error is not caught: the program stops
}

export function named(n: i32): string {
  try {
    check(n);
    return "fine";
  } catch (error) {
    return `${(error as Error).name}/${(error as Error).message}`;
  }
}

// An error is a value that can be made first and thrown later.
export function made(n: i32): string {
  const problem: Error = n > 0 ? new Error("big") : new RangeError("small");
  try {
    throw problem;
  } catch (e) {
    return (e as Error).name + (e as Error).message;
  }
}

function deep(n: i32): i32 {
  if (n === 0) {
    throw new Error("bottom");
  }
  return deep(n - 1) + 1;
}

export function reachesBottom(n: i32): string {
  try {
    return "got " + deep(n);
  } catch (e) {
    return (e as Error).message;
  }
}

// Still working after errors, with what it had.
let thrown: i32 = 0;

export function counted(n: i32): i32 {
  thrown++;
  if (n > 2) {
    throw new Error("too many"); // stop: many
  }
  return thrown;
}

// A method that throws cannot pass the error on: it stops, as `throw` always did.
class Gate {
  limit: i32 = 3;

  enter(n: i32): i32 {
    if (n > this.limit) {
      throw new RangeError("over the limit"); // stop: gate
    }
    return n;
  }

  // An error caught inside the method is a plain error.
  tryEnter(n: i32): i32 {
    try {
      return this.enter(n);
    } catch (e) {
      return -1;
    }
  }
}

export function gate(n: i32): i32 {
  return new Gate().enter(n);
}

// A `try` inside a loop, and in a `catch`, and a thrown error that was kept in a variable.
function parse(text: string): i32 {
  if (text.length === 0) {
    throw new TypeError("empty");
  }
  return text.length;
}

export function lengths(items: string[]): string {
  const out: string[] = [];
  for (const item of items) {
    try {
      out.push("" + parse(item));
    } catch (e) {
      try {
        parse("x");
        out.push("caught " + (e as Error).name);
      } catch (inner) {
        out.push("never");
      }
    }
    if (out.length > 5) {
      break;
    }
  }
  return out.join(",");
}

export function nested(n: i32): string {
  try {
    try {
      check(n);
    } catch (e) {
      if (e instanceof RangeError) {
        throw e;
      }
      return "inner " + (e as Error).message;
    }
    return "none";
  } catch (outer) {
    return "outer " + (outer as Error).message;
  }
}
