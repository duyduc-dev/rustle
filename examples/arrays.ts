// Array work, used by bench/bench.mjs.

// Reading elements in order.
export function sumArray(rounds: i32): number {
  const values: number[] = [];
  for (let i: i32 = 0; i < 10000; i++) {
    values.push(i * 0.5);
  }
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    for (const value of values) {
      total += value;
    }
  }
  return total;
}

// Reading and writing by index.
export function sieve(limit: i32): i32 {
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

// Recursion that passes an array around and swaps elements.
export function sortNumbers(count: i32): i32 {
  const values: i32[] = [];
  let seed: i32 = 12345;
  for (let i: i32 = 0; i < count; i++) {
    seed = (seed * 75 + 74) % 65537;
    values.push(seed);
  }
  quickSort(values, 0, count - 1);
  for (let i: i32 = 1; i < count; i++) {
    if (values[i - 1] > values[i]) {
      return -1;
    }
  }
  return values[toI32(count / 2)];
}

function quickSort(values: i32[], low: i32, high: i32): void {
  if (low >= high) {
    return;
  }
  const pivot: i32 = values[toI32((low + high) / 2)];
  let left: i32 = low;
  let right: i32 = high;
  while (left <= right) {
    while (values[left] < pivot) {
      left++;
    }
    while (values[right] > pivot) {
      right--;
    }
    if (left <= right) {
      const held: i32 = values[left];
      values[left] = values[right];
      values[right] = held;
      left++;
      right--;
    }
  }
  quickSort(values, low, right);
  quickSort(values, left, high);
}

// Arrays inside arrays.
export function multiplyMatrices(size: i32): number {
  const a: number[][] = square(size);
  const b: number[][] = square(size);
  const result: number[][] = square(size);
  for (let i: i32 = 0; i < size; i++) {
    for (let j: i32 = 0; j < size; j++) {
      let sum: number = 0;
      for (let k: i32 = 0; k < size; k++) {
        sum += a[i][k] * b[k][j];
      }
      result[i][j] = sum;
    }
  }
  return result[size - 1][size - 1];
}

function square(size: i32): number[][] {
  const rows: number[][] = [];
  for (let i: i32 = 0; i < size; i++) {
    const row: number[] = [];
    for (let j: i32 = 0; j < size; j++) {
      row.push((i + j) % 10);
    }
    rows.push(row);
  }
  return rows;
}
