// An error thrown in a method reaches the `try` of its caller, as in JS.

class Reader {
  private position = 0;
  private text: string;

  constructor(text: string) {
    this.text = text;
  }

  next(): string {
    if (this.position >= this.text.length) {
      throw new Error("unexpected end");
    }
    const char = this.text[this.position];
    this.position += 1;
    return char;
  }

  // Calls a method that can throw, so it passes the error on too.
  pair(): string {
    return this.next() + this.next();
  }

  // Catches what it calls: it passes nothing on.
  tryPair(): string {
    try {
      return this.pair();
    } catch (e) {
      return "none: " + (e instanceof Error ? e.message : "?");
    }
  }

  skip(count: number): void {
    for (let i = 0; i < count; i++) {
      this.next();
    }
  }

  plain(): number {
    return this.position;
  }
}

function drain(reader: Reader): number {
  let count = 0;
  while (true) {
    reader.next();
    count += 1;
  }
  return count;
}

export function pairs(text: string): string {
  const reader = new Reader(text);
  return reader.tryPair() + "|" + reader.tryPair() + "|" + reader.plain();
}

export function skipped(text: string, count: number): string {
  const reader = new Reader(text);
  try {
    reader.skip(count);
    return "skipped " + reader.plain();
  } catch (e) {
    return "failed at " + reader.plain() + ": " + (e instanceof Error ? e.message : "?");
  }
}

export function drained(text: string): string {
  try {
    return "" + drain(new Reader(text));
  } catch (e) {
    return "drained: " + (e instanceof Error ? e.message : "?");
  }
}
