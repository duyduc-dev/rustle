// Interfaces that classes implement: cycles, collections, generic classes, errors.

interface Animal {
  name: string;
  speak(): string;
}

class Dog implements Animal {
  name: string = "dog";
  friend: Animal | null = null;
  speak(): string {
    return "woof";
  }
}

class Cat implements Animal {
  name: string = "cat";
  friend: Animal | null = null;
  speak(): string {
    return "meow";
  }
}

class Wrapper<T> implements Animal {
  name: string = "wrapper";
  value: T;
  constructor(value: T) {
    this.value = value;
  }
  speak(): string {
    return "wrapped";
  }
}

// An error cannot cross an interface yet, so this is never called through one.
class Risky implements Animal {
  name: string = "risky";
  speak(): string {
    throw new Error("no");
  }
}

function meet(a: Animal, b: Animal): string {
  return a.speak() + "+" + b.speak();
}

export function friends(): string {
  const d = new Dog();
  const c = new Cat();
  d.friend = c;
  c.friend = d;
  const f = d.friend;
  return f !== null ? f.speak() : "none";
}

export function collections(): string {
  const byName = new Map<string, Animal>();
  byName.set("d", new Dog());
  byName.set("c", new Cat());
  const found = byName.get("c");
  const list: Animal[] = [];
  list.push(new Cat());
  list.push(new Dog());
  let out = found !== undefined ? found.speak() : "?";
  for (const a of list) {
    out += " " + a.name;
  }
  return out + " " + list.length + " " + byName.size;
}

export function generic(): string {
  const a: Animal = new Wrapper<number>(1);
  const b: Animal = new Wrapper<string>("x");
  return meet(a, b);
}

export function many(): number {
  let count = 0;
  for (let i = 0; i < 2000; i++) {
    const d = new Dog();
    const c = new Cat();
    d.friend = c;
    c.friend = d;
    const f = d.friend;
    count += f !== null ? f.speak().length : 0;
  }
  return count;
}

export function tuple(): string {
  const pair: [Animal, Animal] = [new Dog(), new Cat()];
  return meet(pair[0], pair[1]);
}

export function risky(): string {
  const r = new Risky();
  return r.name;
}
