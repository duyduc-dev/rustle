// `break label` and `continue label` leave or go on with an outer loop.

export function findPair(target: number): string {
  let found = "none";
  outer: for (let i = 1; i < 10; i++) {
    for (let j = i; j < 10; j++) {
      if (i * j === target) {
        found = i + "x" + j;
        break outer;
      }
    }
  }
  return found;
}

export function skipRows(limit: number): number {
  let total = 0;
  rows: for (let i = 0; i < 5; i++) {
    for (let j = 0; j < 5; j++) {
      if (j > i) {
        continue rows;
      }
      if (i + j > limit) {
        break rows;
      }
      total += i * 10 + j;
    }
    total += 1000;
  }
  return total;
}

export function whileLabel(n: number): number {
  let count = 0;
  let i = 0;
  loop: while (i < n) {
    i++;
    let j = 0;
    while (j < n) {
      j++;
      if (j === 3) {
        continue loop;
      }
      if (i === 4) {
        break loop;
      }
      count += 1;
    }
  }
  return count;
}

export function ofLabel(words: string[]): string {
  let out = "";
  words: for (const word of words) {
    for (const letter of word) {
      if (letter === "x") {
        continue words;
      }
      if (letter === "!") {
        break words;
      }
      out += letter;
    }
    out += ".";
  }
  return out;
}

export function inSwitch(values: number[]): number {
  let total = 0;
  scan: for (let i = 0; i < values.length; i++) {
    const value = values[i];
    switch (value) {
      case 0:
        continue scan;
      case 99:
        break scan;
      default:
        total += value;
    }
    total += 100;
  }
  return total;
}

export function endless(target: number): number {
  let n = 0;
  search: while (true) {
    for (let i = 0; i < 100; i++) {
      n += 1;
      if (n === target) {
        break search;
      }
    }
  }
  return n;
}

export function doLabel(n: number): number {
  let count = 0;
  let i = 0;
  outer: do {
    i++;
    let j = 0;
    do {
      j++;
      if (j === 2) {
        continue outer;
      }
      if (i >= n) {
        break outer;
      }
      count++;
    } while (j < 3);
    count += 100;
  } while (i < 5);
  return count * 1000 + i;
}

export function twoLabels(n: number): number {
  let hits = 0;
  a: for (let i = 0; i < n; i++) {
    b: for (let j = 0; j < n; j++) {
      for (let k = 0; k < n; k++) {
        if (k === 1) {
          continue b;
        }
        if (j === 2) {
          continue a;
        }
        if (i === 3) {
          break a;
        }
        hits += 1;
      }
    }
  }
  return hits;
}
