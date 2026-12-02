// `finally` runs on every way out of a `try`, as in JS.

class Log {
  text = "";

  add(part: string): void {
    this.text += part;
  }
}

function work(log: Log, mode: number): number {
  try {
    log.add("t");
    if (mode === 1) {
      return 10;
    }
    if (mode === 2) {
      throw new Error("boom");
    }
    log.add("u");
  } catch (e) {
    log.add("c");
    if (mode === 2) {
      return 20;
    }
  } finally {
    log.add("f");
  }
  log.add("e");
  return 0;
}

export function modes(mode: number): string {
  const log = new Log();
  const result = work(log, mode);
  return `${result} ${log.text}`;
}

function guarded(log: Log, fail: boolean): number {
  try {
    log.add("a");
    if (fail) {
      throw new Error("no");
    }
    return 1;
  } finally {
    log.add("z");
  }
}

// No `catch`: an error goes on, after the `finally`.
export function passes(fail: boolean): string {
  const log = new Log();
  try {
    const value = guarded(log, fail);
    return `${value} ${log.text}`;
  } catch (e) {
    return `${e instanceof Error ? e.message : "?"} ${log.text}`;
  }
}

function again(log: Log): void {
  try {
    throw new Error("first");
  } catch (e) {
    log.add("c");
    throw new Error("second");
  } finally {
    log.add("f");
  }
}

export function rethrown(): string {
  const log = new Log();
  try {
    again(log);
    return "none";
  } catch (e) {
    return `${e instanceof Error ? e.message : "?"} ${log.text}`;
  }
}

// What `return` gives is worked out before the `finally` runs.
export function valueFirst(): number {
  let n = 1;
  try {
    return n;
  } finally {
    n += 5;
  }
}

// A `return` in `finally` wins.
export function overridden(fail: boolean): number {
  try {
    if (fail) {
      throw new Error("lost");
    }
    return 1;
  } finally {
    return 2;
  }
}

export function nested(): string {
  const log = new Log();
  try {
    try {
      log.add("1");
      return log.text;
    } finally {
      log.add("2");
    }
  } finally {
    log.add("3");
  }
}

export function inLoop(count: number): string {
  const log = new Log();
  for (let i = 0; i < count; i++) {
    try {
      log.add("a");
    } finally {
      log.add("b");
    }
  }
  return log.text;
}
