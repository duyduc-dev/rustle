// A method that returns `this`: calls can be chained.

class Builder {
  private parts: string[] = [];
  add(part: string): this {
    this.parts.push(part);
    return this;
  }
  build(): string {
    return this.parts.join("-");
  }
}

class Stack<T> {
  private items: T[] = [];
  push(x: T): this {
    this.items.push(x);
    return this;
  }
  get size(): number {
    return this.items.length;
  }
}

class Counter {
  count = 0;
  inc(): this {
    this.count++;
    return this;
  }
}

class Base {
  value = 0;
  bump(): this {
    this.value += 1;
    return this;
  }
}

class Derived extends Base {
  double(): this {
    this.value *= 2;
    return this;
  }
}

class Third extends Derived {
  triple(): this {
    this.value *= 3;
    return this;
  }
}

export function run(n: number): string {
  const text = new Builder().add("a").add(String(n)).build();
  const s = new Stack<number>().push(n).push(2).push(3);
  const c = new Counter().inc().inc();
  const d = new Derived().bump().double();
  const t = new Third().bump().double().triple().bump();
  return `${text}|${s.size}|${c.count}|${d.value}|${t.value}`;
}
