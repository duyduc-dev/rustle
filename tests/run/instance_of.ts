// `instanceof` with the classes of the program: a value of an interface or a base
// class is checked for the class it really is, and is that class inside the `if`.

interface Animal {
  name: string;
  speak(): string;
}

class Dog implements Animal {
  name: string = "dog";
  tricks: number = 3;
  speak(): string {
    return "woof";
  }
  fetch(): string {
    return this.name + " fetches " + this.tricks;
  }
}

class Cat implements Animal {
  name: string = "cat";
  speak(): string {
    return "meow";
  }
  purr(): string {
    return this.name + " purrs";
  }
}

class Vehicle {
  wheels: number = 4;
  describe(): string {
    return "vehicle " + this.wheels;
  }
}

class Car extends Vehicle {
  doors: number = 4;
}

class SportsCar extends Car {
  top: number = 300;
}

class Bike extends Vehicle {
  wheels: number = 2;
}

function who(a: Animal): string {
  if (a instanceof Dog) {
    return a.fetch();
  } else if (a instanceof Cat) {
    return a.purr();
  }
  return "other";
}

function animals(): Animal[] {
  return [new Dog(), new Cat()];
}

function vehicles(): Vehicle[] {
  return [new Vehicle(), new Car(), new SportsCar(), new Bike()];
}

export function whoIs(n: i32): string {
  return who(animals()[n]);
}

export function isDog(n: i32): boolean {
  return animals()[n] instanceof Dog;
}

export function maybe(flag: boolean): string {
  const a: Animal | null = flag ? new Dog() : null;
  return a instanceof Dog ? a.fetch() : "none";
}

export function both(n: i32): string {
  const a = animals()[n];
  return a instanceof Cat && a.name === "cat" ? a.purr() : a.speak();
}

export function early(n: i32): string {
  const a = animals()[n];
  if (!(a instanceof Dog)) {
    return "not a dog";
  }
  return a.fetch() + a.tricks;
}

// A class that others extend is also true for its subclasses.
export function doors(n: i32): number {
  const v = vehicles()[n];
  if (v instanceof Car) {
    return v.doors;
  }
  return v.wheels;
}

export function isVehicleKind(n: i32): string {
  const v = vehicles()[n];
  return (v instanceof SportsCar ? "S" : "-") + (v instanceof Car ? "C" : "-") + (v instanceof Bike ? "B" : "-");
}

export function reassigned(): string {
  let a: Animal = new Dog();
  if (a instanceof Dog) {
    a = new Cat();
    return a.speak();
  }
  return "no";
}
