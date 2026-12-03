// `T extends X` on classes and interfaces.

interface Named {
  name: string;
}

class Dog implements Named {
  name: string;
  constructor(name: string) {
    this.name = name;
  }
}

interface Tag {
  name: string;
  weight: number;
}

class Shelf<T extends Named> {
  items: T[] = [];
  add(item: T): void {
    this.items.push(item);
  }
  names(): string {
    return this.items.map((item) => item.name).join(",");
  }
}

class Total<T extends number> {
  sum: number = 0;
  add(x: T): void {
    this.sum += x;
  }
}

interface Holder<T extends Named> {
  item: T;
}

export function shelves(count: i32): string {
  const dogs = new Shelf<Dog>();
  const tags = new Shelf<Tag>();
  for (let i: i32 = 0; i < count; i++) {
    dogs.add(new Dog(`d${i}`));
    const tag: Tag = { name: `t${i}`, weight: i };
    tags.add(tag);
  }
  return `${dogs.names()} ${tags.names()}`;
}

export function totals(count: i32): number {
  const total = new Total<number>();
  for (let i: i32 = 0; i < count; i++) {
    total.add(i * 1.5);
  }
  return total.sum;
}

export function holders(name: string): string {
  const holder: Holder<Tag> = { item: { name, weight: 2 } };
  return `${holder.item.name}${holder.item.weight}`;
}
