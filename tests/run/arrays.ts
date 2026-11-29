// Array behavior. Where nothing stops the program, results must equal plain JS.
// Lines marked `stop:` are where the run test expects a stop message to point.

// ----- Basics -----

export function literals(): number {
  const numbers: number[] = [1, 2.5, 3];
  const integers: i32[] = [-1, 0, 2147483647];
  const flags: boolean[] = [true, false];
  const words: Array<string> = ["a", "bc"];
  const nothing: number[] = [];
  let total: number = numbers.length * 1000 + integers.length * 100;
  total += flags.length * 10 + words.length + nothing.length;
  return total + numbers[1] + integers[2] + words[1].length;
}

export function sumByIndex(n: i32): number {
  const a: i32[] = [];
  for (let i: i32 = 0; i < n; i++) {
    a.push(i * 2);
  }
  let total: number = 0;
  for (let i: i32 = 0; i < a.length; i++) {
    total += a[i];
  }
  return total;
}

export function indexByNumber(i: number): number {
  const a: number[] = [10, 20, 30];
  return a[i];
}

export function widenedElements(i: i32): number {
  const a: number[] = [i, 0.5, i + 1];
  return a[0] + a[1] + a[2];
}

export function pushReturnsLength(): i32 {
  const a: string[] = ["x"];
  const first: i32 = a.push("y");
  return first * 10 + a.push("z");
}

// ----- Sharing -----

export function assignmentShares(): string {
  const a: i32[] = [1, 2];
  const b: i32[] = a;
  b.push(3);
  a[0] = 9;
  return `${a.length} ${b[0]} ${b[2]}`;
}

export function functionsShare(): string {
  const a: number[] = [1];
  modify(a);
  replace(a);
  return `${a.length} ${a[0]} ${a[1]}`;
}

function modify(items: number[]): void {
  items[0] = 100;
  items.push(5);
}

// Giving the parameter a new array leaves the caller's array alone.
function replace(items: number[]): void {
  items = [0];
  items.push(1);
}

export function returnedArray(n: i32): number {
  const a: number[] = squares(n);
  return squares(n + 1)[n] + a.length;
}

function squares(n: i32): number[] {
  const out: number[] = [];
  for (let i: i32 = 0; i < n; i++) {
    out.push(i * i);
  }
  return out;
}

export function nested(size: i32): string {
  const grid: i32[][] = [];
  for (let y: i32 = 0; y < size; y++) {
    const row: i32[] = [];
    for (let x: i32 = 0; x < size; x++) {
      row.push(x);
    }
    grid.push(row);
  }
  for (let y: i32 = 0; y < size; y++) {
    grid[y][y] += 100;
    grid[y][0]++;
  }
  const first: i32[] = grid[0];
  first.push(7);
  let text: string = "";
  for (const row of grid) {
    for (const cell of row) {
      text += `${cell},`;
    }
    text += ";";
  }
  return text;
}

export function sameRowTwice(): i32 {
  const row: i32[] = [1];
  const grid: i32[][] = [row, row];
  grid[0].push(2);
  grid[1][0] = 5;
  return grid[1].length * 10 + row[0];
}

// ----- Compound assignment -----

export function compoundElements(x: i32): string {
  const n: number[] = [10, 10, 10, 10, 10, 10, 10];
  n[0] += x;
  n[1] -= x;
  n[2] *= x;
  n[3] /= x;
  n[4] %= x;
  n[5]++;
  --n[6];
  const i: i32[] = [10, 10];
  i[0] += x * 2;
  i[1] %= x;
  const s: string[] = ["a"];
  s[0] += x;
  s[0] += "!" + s[0];
  return `${n[0]} ${n[1]} ${n[2]} ${n[3]} ${n[4]} ${n[5]} ${n[6]} ${i[0]} ${i[1]} ${s[0]}`;
}

export function zeroDividedByZero(x: i32): number {
  const a: number[] = [0];
  a[0] /= x;
  return a[0] * 2;
}

// ----- Order of evaluation -----

export function indexIsEvaluatedOnce(): string {
  const a: i32[] = [0, 0, 0];
  const calls: i32[] = [];
  a[next(calls)] += 10;
  a[next(calls)]++;
  a[next(calls)] = 7;
  return `${a[0]} ${a[1]} ${a[2]} ${calls.length}`;
}

function next(calls: i32[]): i32 {
  calls.push(0);
  return calls.length - 1;
}

export function oldValueIsReadFirst(): i32 {
  const a: i32[] = [1];
  // `overwrite` runs after `a[0]` has been read, so the result is 1 + 5.
  a[0] += overwrite(a);
  return a[0];
}

function overwrite(a: i32[]): i32 {
  a[0] = 1000;
  return 5;
}

export function usesItself(): string {
  const a: i32[] = [1, 2, 3];
  a.push(a[0]);
  a.push(a.length);
  a.push(a.pop());
  a[0] = a.pop();
  a[a.length - 1] += a[0];
  a[a.length - 2] += a.pop();
  let text: string = "";
  for (const item of a) {
    text += item;
  }
  return text;
}

// ----- pop -----

export function popValues(): number {
  const a: number[] = [1, 2, 3];
  const last: number = a.pop();
  a.pop();
  return last * 10 + a.length;
}

export function popEmptyWithoutUsingIt(): i32 {
  const a: number[] = [];
  a.pop();
  a.pop();
  return a.length;
}

// ----- for ... of -----

export function forOfSeesAddedItems(): string {
  const a: i32[] = [1];
  let seen: string = "";
  for (const item of a) {
    seen += item;
    if (item < 5) {
      a.push(item + 1);
    }
  }
  return seen;
}

export function forOfStopsWhenShortened(): i32 {
  const a: i32[] = [1, 2, 3, 4, 5, 6];
  let total: i32 = 0;
  for (const item of a) {
    a.pop();
    total = total * 10 + item;
  }
  return total;
}

export function forOfKeepsTheOriginalList(): i32 {
  let a: i32[] = [1, 2, 3];
  let total: i32 = 0;
  for (const item of a) {
    a = [100];
    total += item;
  }
  return total * 1000 + a[0];
}

export function forOfVariableIsACopy(): i32 {
  const a: i32[] = [1, 2];
  let total: i32 = 0;
  for (let item of a) {
    item += 10;
    total += item;
  }
  return total * 100 + a[0] + a[1];
}

export function forOfJumps(n: i32): i32 {
  const a: i32[] = [0, 1, 2, 3, 4, 5];
  let total: i32 = 0;
  for (let i: i32 = 0; i < n; i++) {
    for (const item of a) {
      if (item === 1) {
        continue;
      }
      if (item > i) {
        break;
      }
      total += item;
    }
    if (i === 2) {
      continue;
    }
    for (const item of [i, i]) {
      const item: i32 = 1000;
      total += item;
    }
  }
  return total;
}

export function forOverLiteralAndCall(): number {
  let total: number = 0;
  for (const word of ["a", "bb"]) {
    total += word.length;
  }
  for (const square of squares(4)) {
    total += square;
  }
  return total;
}

export function elementAsCounter(): i32 {
  const counter: i32[] = [0];
  let total: i32 = 0;
  for (counter[0] = 0; counter[0] < 5; counter[0]++) {
    const counter: i32 = 3;
    total += counter;
  }
  return total * 10 + counter[0];
}

// ----- Larger -----

export function countPrimes(limit: i32): i32 {
  const composite: boolean[] = [];
  for (let i: i32 = 0; i <= limit; i++) {
    composite.push(false);
  }
  let count: i32 = 0;
  for (let i: i32 = 2; i <= limit; i++) {
    if (!composite[i]) {
      count++;
      for (let j: i32 = i + i; j <= limit; j += i) {
        composite[j] = true;
      }
    }
  }
  return count;
}

// Names the runtime library uses.
export function Array(Array: i32): i32 {
  const ArrayIter: i32[] = [Array];
  return ArrayIter[0];
}

// ----- Must stop with an error -----

export function readAt(i: number): number {
  const a: number[] = [1, 2, 3];
  return a[i]; // stop: read
}

export function writeAt(i: i32): i32 {
  const a: i32[] = [1, 2, 3];
  a[i] = 0; // stop: write
  return a.length;
}

export function addAt(i: i32): i32 {
  const a: i32[] = [2147483647];
  a[i] += 1; // stop: add
  return a[0];
}

export function popTooMany(n: i32): i32 {
  const a: i32[] = [1];
  let last: i32 = 0;
  for (let i: i32 = 0; i < n; i++) {
    last = a.pop(); // stop: pop
  }
  return last;
}

export function nestedAt(y: i32, x: i32): i32 {
  const grid: i32[][] = [[1]];
  if (x > 100) {
    return 0;
  } else if (grid[y][x] > 0) { // stop: nested
    return 1;
  }
  return 2;
}

export function loopCondition(n: i32): i32 {
  const a: i32[] = [1, 1];
  let i: i32 = 0;
  while (a[i] < n) { // stop: condition
    i++;
  }
  return i;
}

export function insideHelper(i: i32): i32 {
  return pick([4, 5], i);
}

function pick(a: i32[], i: i32): i32 {
  return a[i]; // stop: helper
}

export function converts(x: number): i32 {
  const y: i32 = toI32(x); // stop: convert
  return y;
}
