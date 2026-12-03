// `sort()` without a function compares the items as text, as JS does:
// 10 comes before 9.

export function words(text: string): string {
  const list = text.split(",");
  const sorted = list.sort();
  // The array itself is sorted, and `sort` gives it back.
  return sorted.join("|") + "/" + list.join("|");
}

export function numbers(n: i32): string {
  const list: number[] = [];
  for (let i: i32 = 0; i < n; i += 1) {
    list.push(((i * 37) % 23) - 5);
  }
  list.sort();
  return list.join(",");
}

export function wholes(): string {
  const list: i32[] = [100, 9, 25, 1, -3, 10, 0, -20];
  list.sort();
  return list.join(",");
}

export function fractions(): string {
  const list: number[] = [0.5, 10, 1e21, -0.5, 2, 1.5, 0.05, 1e-7, 100];
  list.sort();
  return list.join(",");
}

export function mixedCase(): string {
  const list = ["b", "B", "a", "A", "é", "z", "Z", "ab", "aB", ""];
  return list.sort().join("|");
}

export function stable(): string {
  const list = ["1", "01", "001", "1", "10"];
  return list.sort().join(",");
}

export function textUnion(): string {
  const list: ("up" | "down" | "left")[] = ["up", "left", "down", "up"];
  list.sort();
  return list.join(",");
}

export function emptyAndOne(): number {
  const a: string[] = [];
  const b = ["x"];
  return a.sort().length * 10 + b.sort().length;
}

export function chained(text: string): string {
  return [...text.split(" ")].sort().reverse().join(" ");
}
