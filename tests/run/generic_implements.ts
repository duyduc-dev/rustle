// A class that implements a generic interface.

interface Repo<T> {
  get(index: number): T;
  add(item: T): void;
  size(): number;
}

class Memory<T> implements Repo<T> {
  items: T[] = [];
  get(index: number): T {
    return this.items[index];
  }
  add(item: T): void {
    this.items.push(item);
  }
  size(): number {
    return this.items.length;
  }
}

class Names implements Repo<string> {
  private all: string[] = [];
  get(index: number): string {
    return this.all[index].toUpperCase();
  }
  add(item: string): void {
    this.all.push(item);
  }
  size(): number {
    return this.all.length * 10;
  }
}

function fill(repo: Repo<number>, n: number): number {
  for (let i = 0; i < n; i++) {
    repo.add(i * 3);
  }
  return repo.size();
}

function total(repo: Repo<number>): number {
  let sum = 0;
  for (let i = 0; i < repo.size(); i++) {
    sum += repo.get(i);
  }
  return sum;
}

export function numbers(n: number): number {
  const memory: Repo<number> = new Memory<number>();
  return fill(memory, n) * 1000 + total(memory);
}

export function words(text: string): string {
  const repo: Repo<string> = new Names();
  for (const w of text.split(" ")) {
    repo.add(w);
  }
  const strings = new Memory<string>();
  strings.add(text);
  return repo.get(0) + repo.size() + strings.get(0);
}
