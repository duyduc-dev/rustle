// Inheritance: a subclass is its base class, with `super`, overriding and `protected`.

class Animal {
  name: string;
  legs: number = 4;
  private secret: number = 7;
  constructor(name: string) {
    this.name = name;
  }
  speak(): string {
    return "...";
  }
  describe(): string {
    return this.name + " says " + this.speak();
  }
  reveal(): number {
    return this.secret;
  }
}

class Dog extends Animal {
  tricks: number;
  constructor(name: string, tricks: number) {
    super(name);
    this.tricks = tricks;
  }
  speak(): string {
    return "woof";
  }
  fetch(): string {
    return this.name + " fetches " + this.tricks;
  }
}

class Puppy extends Dog {
  speak(): string {
    return super.speak() + "!";
  }
}

// No constructor of its own: the base one is used.
class Cat extends Animal {
  speak(): string {
    return "meow";
  }
}

class Counter {
  protected count: number = 0;
  protected step(): number {
    return 1;
  }
  tick(): number {
    this.count += this.step();
    return this.count;
  }
}

class DoubleCounter extends Counter {
  protected step(): number {
    return 2;
  }
  total(): number {
    return this.count * 10;
  }
}

interface Named {
  name: string;
}

class Person implements Named {
  name: string = "p";
}

class Student extends Person {
  school: string = "s";
}

class Chain {
  value: number;
  constructor(value: number) {
    this.value = value;
  }
  add(by: number): Chain {
    this.value += by;
    return this;
  }
}

class Doubler extends Chain {
  add(by: number): Chain {
    return super.add(by * 2);
  }
}

function chorus(animals: Animal[]): string {
  let out = "";
  for (const a of animals) {
    out += a.describe() + ";";
  }
  return out;
}

function nameOf(n: Named): string {
  return n.name;
}

export function basics(): string {
  const d = new Dog("rex", 3);
  return d.describe() + " " + d.fetch() + " " + d.legs + " " + d.reveal();
}

export function polymorphism(): string {
  return chorus([new Animal("generic"), new Dog("rex", 1), new Puppy("bit", 2), new Cat("tom")]);
}

export function superCalls(): string {
  const p = new Puppy("bit", 5);
  return p.speak() + " " + p.describe() + " " + p.fetch();
}

export function implicitConstructor(): string {
  const c = new Cat("tom");
  return c.describe() + c.legs;
}

export function protectedMembers(): number {
  const c = new DoubleCounter();
  c.tick();
  c.tick();
  return c.total() + c.tick();
}

export function upcasts(): string {
  const a: Animal = new Puppy("x", 1);
  const b: Animal = a;
  const maybe: Animal | null = new Cat("y");
  return a.speak() + b.name + (maybe !== null ? maybe.speak() : "");
}

export function writes(): string {
  const a: Animal = new Dog("old", 1);
  a.name = "new";
  a.legs += 1;
  return a.describe() + a.legs;
}

export function throughInterface(): string {
  const s = new Student();
  return nameOf(s) + s.school;
}

export function returnsThis(): number {
  const c = new Doubler(1);
  c.add(1).add(2);
  return c.value;
}

export function sameObject(): boolean {
  const a: Animal = new Dog("same", 1);
  const b: Animal = a;
  return a === b && a !== new Cat("other");
}
