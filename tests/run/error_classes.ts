// A class that extends `Error`: it can be thrown, and `instanceof` gives the
// class back in a `catch`.

class NotFound extends Error {
  code: i32;
  constructor(message: string, code: i32) {
    super(message);
    this.code = code;
  }
  describe(): string {
    return this.message + "#" + this.code;
  }
}

class Plain extends Error {}

class Named extends Error {
  constructor(message: string) {
    super(message);
    this.name = "Named";
  }
}

class Bad extends RangeError {
  constructor() {
    super("out of range");
  }
}

function check(n: i32): i32 {
  if (n < 0) {
    throw new NotFound("negative", n);
  }
  return n;
}

export function lookup(n: i32): string {
  try {
    if (n === 1) throw new NotFound("missing " + n, 404);
    if (n === 2) throw new Plain("plain");
    if (n === 3) throw new Named("named");
    if (n === 4) throw new Error("builtin");
    if (n === 5) throw new Plain();
    if (n === 6) throw new Bad();
    return "ok";
  } catch (e) {
    if (e instanceof NotFound) {
      return "NotFound " + e.describe() + " " + e.code + " " + e.name;
    }
    if (e instanceof Named) {
      return "Named " + e.name + ":" + e.message;
    }
    if (e instanceof Plain) {
      return "Plain [" + e.message + "] " + e.name;
    }
    if (e instanceof Bad) {
      return "Bad " + e.message + " " + e.name;
    }
    return "other " + (e as Error).message + " " + (e instanceof Error);
  }
}

export function sum(a: i32, b: i32): string {
  try {
    return "" + (check(a) + check(b));
  } catch (e) {
    return e instanceof NotFound ? "bad " + e.code : "?";
  }
}

// What the program sees of a custom error through the `Error` type.
export function asError(n: i32): string {
  try {
    check(n);
    return "fine";
  } catch (e) {
    const error: Error = e as Error;
    return error.name + "/" + error.message + "/" + (error instanceof NotFound);
  }
}

export function again(n: i32): string {
  try {
    try {
      check(n);
      return "none";
    } catch (e) {
      if (e instanceof Plain) {
        return "plain";
      }
      throw e;
    } finally {
      n += 1;
    }
  } catch (e) {
    return "outer " + (e as Error).message + " " + n;
  }
}

export function direct(n: i32): string {
  const error: Error = n > 0 ? new Plain("a") : new NotFound("b", n);
  return error.message + (error instanceof NotFound);
}

// A custom error that nothing in the program catches reaches the JS caller.
export function explode(n: i32): i32 {
  if (n > 0) {
    throw new NotFound("boom " + n, n);
  }
  return n;
}

export function renamed(n: i32): i32 {
  if (n > 0) {
    throw new Named("renamed " + n);
  }
  return n;
}

