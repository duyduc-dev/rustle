// Code built on array methods, for the benchmark.

interface Entry {
  id: i32;
  score: number;
}

function scattered(length: i32): number[] {
  const list: number[] = [];
  let at: i32 = 1;
  for (let i: i32 = 0; i < length; i++) {
    at = (at * 75 + 74) % 65537;
    list.push(at + 0.5);
  }
  return list;
}

export function sortScattered(rounds: i32): number {
  const list: number[] = scattered(100000);
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    const sorted: number[] = list.slice().sort((a: number, b: number): number => a - b);
    total += sorted[0] + sorted[sorted.length - 1];
  }
  return total;
}

export function sortEntries(rounds: i32): number {
  const entries: Entry[] = scattered(100000).map((score: number, i: i32): Entry => ({ id: i, score: score }));
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    const sorted: Entry[] = entries.slice().sort((a: Entry, b: Entry): number => a.score - b.score);
    total += sorted[0].id;
  }
  return total;
}

export function searchNumbers(rounds: i32): i32 {
  const list: number[] = scattered(10000);
  let found: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    found += list.indexOf(list[round % list.length]);
    if (list.includes(-1)) {
      found++;
    }
  }
  return found;
}

export function copyAndJoin(rounds: i32): i32 {
  const list: number[] = scattered(1000);
  let total: i32 = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    const twice: number[] = list.slice(1).concat(list).reverse();
    total += twice.join(" ").length;
  }
  return total;
}
