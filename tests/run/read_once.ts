// Loops that use variables of the top level, which are read once before a loop
// that cannot give them other values, and each time otherwise.

interface Crate { size: number; }

// Called by the first value below, before `late` has a value. Its loop does not
// go round, so it must not read `late`.
function early(times: i32): i32 {
  let count: i32 = 0;
  for (let i: i32 = 0; i < times; i++) count += late.length;
  return count;
}

let numbers: number[] = [1, 2, 3];
let scale: number = 2;
let word: string = "ab";
let box: Crate = { size: 1 };
let counts: Map<string, i32> = new Map<string, i32>();
let spare: number[] | null = [5];
const first: i32 = early(0);
let late: number[] = [1];

export function sum(): number {
  let total: number = 0;
  for (let i: i32 = 0; i < numbers.length; i++) total += numbers[i] * scale;
  return total + first;
}

// The array itself changes while the loop runs: it is still the same one.
export function grow(n: i32): string {
  numbers = [n];
  while (numbers.length < 6) numbers.push(numbers[numbers.length - 1] + 1);
  for (let i: i32 = 0; i < numbers.length; i++) numbers[i] *= scale;
  return numbers.join();
}

// The loop gives the variable another value.
export function replaced(n: i32): string {
  numbers = [1];
  let seen: string = "";
  for (let i: i32 = 0; i < n; i++) {
    seen += `${numbers.length};`;
    numbers = numbers.concat([i]);
  }
  return seen + numbers.join();
}

function swap(i: i32): void {
  numbers = [i, i];
  scale += 1;
}

// So does a function that the loop calls.
export function called(n: i32): number {
  numbers = [0];
  scale = 1;
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) {
    swap(i);
    total += numbers[1] * scale;
  }
  return total;
}

export function stored(n: i32): number {
  scale = 1;
  const change: () => void = (): void => { scale *= 2; };
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) {
    change();
    total += scale;
  }
  return total;
}

export function arrows(n: i32): number {
  numbers = [1, 2];
  scale = 3;
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) {
    total += numbers.map((value: number): number => value * scale)[1];
    scale += 1;
  }
  return total;
}

export function nested(n: i32): string {
  word = "xyz";
  numbers = [4, 5];
  let text: string = "";
  for (let i: i32 = 0; i < n; i++) {
    for (const value of numbers) {
      text += `${word}${value}${box.size};`;
    }
    box.size += 1;
  }
  box.size = 1;
  return text;
}

export function letters(): string {
  word = "hello";
  let text: string = "";
  for (const letter of word) text += letter + word.length;
  return text;
}

export function tally(n: i32): i32 {
  counts = new Map<string, i32>();
  for (let i: i32 = 0; i < n; i++) {
    const key: string = word + (i % 3);
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return counts.size;
}

export function maybe(n: i32): number {
  spare = n > 0 ? [n] : null;
  let total: number = 0;
  for (let i: i32 = 0; i < n; i++) total += (spare?.length ?? 0) + (spare === null ? 0 : 1);
  return total;
}
