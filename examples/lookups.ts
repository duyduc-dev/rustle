// Code built on maps, sets and parsing, for the benchmark.

// Counting with text keys.
export function countWords(rounds: i32): i32 {
  const words: string[] = [];
  for (let i: i32 = 0; i < 10000; i++) {
    words.push(`word${(i * 7919) % 1000}`);
  }
  let total: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    const counts: Map<string, i32> = new Map<string, i32>();
    for (const word of words) {
      counts.set(word, (counts.get(word) ?? 0) + 1);
    }
    total += counts.size;
  }
  return total;
}

// A set of numbers, filled, asked and emptied.
export function churnSet(n: i32): i32 {
  const set: Set<i32> = new Set<i32>();
  let hits: i32 = 0;
  for (let i: i32 = 0; i < n; i++) {
    set.add(i);
    if (set.has((i * 31) % n)) {
      hits++;
    }
    if (i >= 1000) {
      set.delete(i - 1000);
    }
  }
  return hits + set.size;
}

// Going through a large map.
export function walkMap(rounds: i32): number {
  const map: Map<i32, number> = new Map<i32, number>();
  for (let i: i32 = 0; i < 100000; i++) {
    map.set(i, i * 0.5);
  }
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    for (const value of map.values()) {
      total += value;
    }
  }
  return total;
}

// Reading numbers from lines of text.
export function parseLines(rounds: i32): number {
  const lines: string[] = [];
  for (let i: i32 = 0; i < 1000; i++) {
    lines.push(`${i},${i * 1.5},name${i}`);
  }
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    for (const line of lines) {
      const parts: string[] = line.split(",");
      total += Number(parts[0]) + Number(parts[1]) + parts[2].length;
    }
  }
  return total;
}
